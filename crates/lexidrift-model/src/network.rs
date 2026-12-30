//! The network: BERT with a gap to fill, of any size, and a small part that judges the slip.

use crate::weights::Weights;
use crate::words::FEATURES;
use serde::Deserialize;

/// The part of `config.json` that is needed.
#[derive(Deserialize)]
struct Config {
    model_type: String,
    hidden_act: String,
    hidden_size: usize,
    intermediate_size: usize,
    layer_norm_eps: f32,
    max_position_embeddings: usize,
    num_attention_heads: usize,
    num_hidden_layers: usize,
    type_vocab_size: usize,
    vocab_size: usize,
}

/// Rows of numbers, all equally long.
struct Table {
    width: usize,
    all: Vec<f32>,
}

impl Table {
    fn row(&self, i: usize) -> &[f32] {
        &self.all[i * self.width..][..self.width]
    }
}

struct Linear {
    weight: Table,
    bias: Vec<f32>,
}

struct Norm {
    scale: Vec<f32>,
    shift: Vec<f32>,
    tiny: f32,
}

struct Layer {
    query: Linear,
    key: Linear,
    value: Linear,
    joined: Linear,
    norm: Norm,
    wide: Linear,
    narrow: Linear,
    last_norm: Norm,
}

pub struct Network {
    heads: usize,
    words: Table,
    places: Table,
    parts: Table,
    norm: Norm,
    layers: Vec<Layer>,
    gap: Linear,
    gap_norm: Norm,
    gap_bias: Vec<f32>,
    slips: [Linear; 2],
    trust: f32,
    unknown: f32,
}

impl Network {
    pub fn read(config: &str, weights: &Weights) -> Result<Self, String> {
        let c: Config = serde_json::from_str(config).map_err(|e| e.to_string())?;
        let size = c.hidden_size;
        if c.model_type != "bert"
            || c.hidden_act != "gelu"
            || !size.is_multiple_of(c.num_attention_heads.max(1))
        {
            return Err("this version cannot run this kind of model".to_owned());
        }
        let table = |name: &str, rows, width| {
            Ok::<_, String>(Table { width, all: weights.get(name, &[rows, width])? })
        };
        let linear = |name: &str, from, to| {
            let weight = table(&format!("{name}.weight"), to, from)?;
            Ok::<_, String>(Linear { weight, bias: weights.get(&format!("{name}.bias"), &[to])? })
        };
        let norm = |name: &str| {
            let get = |part| weights.get(&format!("{name}.LayerNorm.{part}"), &[size]);
            Ok::<_, String>(Norm { scale: get("weight")?, shift: get("bias")?, tiny: c.layer_norm_eps })
        };
        let layer = |i| {
            let name = |part: &str| format!("reader.bert.encoder.layer.{i}.{part}");
            Ok::<_, String>(Layer {
                query: linear(&name("attention.self.query"), size, size)?,
                key: linear(&name("attention.self.key"), size, size)?,
                value: linear(&name("attention.self.value"), size, size)?,
                joined: linear(&name("attention.output.dense"), size, size)?,
                norm: norm(&name("attention.output"))?,
                wide: linear(&name("intermediate.dense"), size, c.intermediate_size)?,
                narrow: linear(&name("output.dense"), c.intermediate_size, size)?,
                last_norm: norm(&name("output"))?,
            })
        };
        let start = "reader.bert.embeddings";
        Ok(Self {
            heads: c.num_attention_heads,
            words: table(&format!("{start}.word_embeddings.weight"), c.vocab_size, size)?,
            places: table(&format!("{start}.position_embeddings.weight"), c.max_position_embeddings, size)?,
            parts: table(&format!("{start}.token_type_embeddings.weight"), c.type_vocab_size, size)?,
            norm: norm(start)?,
            layers: (0..c.num_hidden_layers).map(layer).collect::<Result<_, _>>()?,
            gap: linear("reader.cls.predictions.transform.dense", size, size)?,
            gap_norm: norm("reader.cls.predictions.transform")?,
            gap_bias: weights.get("reader.cls.predictions.bias", &[c.vocab_size])?,
            slips: [linear("slips.0", FEATURES, 32)?, linear("slips.2", 32, 1)?],
            trust: weights.get("trust", &[])?[0],
            unknown: weights.get("unknown", &[])?[0],
        })
    }

    /// How well each word fits the gap, and how likely its slip is. `gap` and `second` are places in `read`:
    /// the gap, and where the second part starts.
    pub fn scores(
        &self,
        read: &[usize],
        gap: usize,
        second: usize,
        ids: &[Option<usize>],
        features: &[[f32; FEATURES]],
    ) -> Vec<f32> {
        let mut rows: Vec<Vec<f32>> = read
            .iter()
            .enumerate()
            .map(|(i, id)| {
                let mut row = self.words.row(*id).to_vec();
                add(&mut row, self.places.row(i));
                add(&mut row, self.parts.row(usize::from(i >= second)));
                self.norm.apply(&mut row);
                row
            })
            .collect();
        for layer in &self.layers {
            layer.apply(&mut rows, self.heads);
        }
        let mut at_gap = self.gap.apply(&rows[gap]);
        gelu(&mut at_gap);
        self.gap_norm.apply(&mut at_gap);
        let all: Vec<f32> = self
            .gap_bias
            .iter()
            .enumerate()
            .map(|(i, bias)| dot(self.words.row(i), &at_gap) + bias)
            .collect();
        // Relative to every word there is, so that scores can be compared between sentences.
        let top = all.iter().copied().fold(f32::MIN, f32::max);
        let total = top + all.iter().map(|x| (x - top).exp()).sum::<f32>().ln();
        ids.iter()
            .zip(features)
            .map(|(id, features)| {
                let mut slip = self.slips[0].apply(features);
                gelu(&mut slip);
                let fits = id.map_or(self.unknown, |id| all[id] - total);
                self.trust * fits + self.slips[1].apply(&slip)[0]
            })
            .collect()
    }
}

impl Layer {
    fn apply(&self, rows: &mut [Vec<f32>], heads: usize) {
        let each = |part: &Linear| -> Vec<Vec<f32>> { rows.iter().map(|row| part.apply(row)).collect() };
        let (queries, keys, values) = (each(&self.query), each(&self.key), each(&self.value));
        let width = queries[0].len() / heads;
        for (row, query) in rows.iter_mut().zip(&queries) {
            let mut seen = vec![0.0; row.len()];
            for head in 0..heads {
                let part = head * width..(head + 1) * width;
                let mut looks: Vec<f32> = keys
                    .iter()
                    .map(|key| dot(&query[part.clone()], &key[part.clone()]) / (width as f32).sqrt())
                    .collect();
                softmax(&mut looks);
                for (look, value) in looks.iter().zip(&values) {
                    for (sum, x) in seen[part.clone()].iter_mut().zip(&value[part.clone()]) {
                        *sum += look * x;
                    }
                }
            }
            add(row, &self.joined.apply(&seen));
            self.norm.apply(row);
            let mut wide = self.wide.apply(row);
            gelu(&mut wide);
            add(row, &self.narrow.apply(&wide));
            self.last_norm.apply(row);
        }
    }
}

impl Linear {
    fn apply(&self, x: &[f32]) -> Vec<f32> {
        self.bias.iter().enumerate().map(|(i, bias)| dot(self.weight.row(i), x) + bias).collect()
    }
}

impl Norm {
    fn apply(&self, x: &mut [f32]) {
        let count = x.len() as f32;
        let mean = x.iter().sum::<f32>() / count;
        let spread = x.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / count;
        let by = (spread + self.tiny).sqrt();
        for ((v, scale), shift) in x.iter_mut().zip(&self.scale).zip(&self.shift) {
            *v = (*v - mean) / by * scale + shift;
        }
    }
}

/// Eight sums at once, which the processor can do in one step.
fn dot(a: &[f32], b: &[f32]) -> f32 {
    let ((a, a_rest), (b, b_rest)) = (a.as_chunks::<8>(), b.as_chunks::<8>());
    let mut sums = [0.0_f32; 8];
    for (a, b) in a.iter().zip(b) {
        for i in 0..8 {
            sums[i] += a[i] * b[i];
        }
    }
    sums.iter().sum::<f32>() + a_rest.iter().zip(b_rest).map(|(a, b)| a * b).sum::<f32>()
}

fn add(to: &mut [f32], more: &[f32]) {
    to.iter_mut().zip(more).for_each(|(a, b)| *a += b);
}

fn softmax(x: &mut [f32]) {
    let top = x.iter().copied().fold(f32::MIN, f32::max);
    x.iter_mut().for_each(|v| *v = (*v - top).exp());
    let total: f32 = x.iter().sum();
    x.iter_mut().for_each(|v| *v /= total);
}

fn gelu(x: &mut [f32]) {
    x.iter_mut().for_each(|v| *v *= 0.5 * (1.0 + libm::erff(*v * std::f32::consts::FRAC_1_SQRT_2)));
}
