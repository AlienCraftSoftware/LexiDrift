//! Reads the numbers of a model out of a `.safetensors` file.

use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize)]
struct Entry {
    dtype: String,
    shape: Vec<usize>,
    data_offsets: [usize; 2],
}

pub struct Weights<'a> {
    entries: HashMap<String, Entry>,
    data: &'a [u8],
}

impl<'a> Weights<'a> {
    pub fn read(file: &'a [u8]) -> Result<Self, String> {
        let damaged = || "the model file is damaged".to_owned();
        let (length, rest) = file.split_first_chunk::<8>().ok_or_else(damaged)?;
        let length = usize::try_from(u64::from_le_bytes(*length)).map_err(|_| damaged())?;
        let (header, data) = rest.split_at_checked(length).ok_or_else(damaged)?;
        let mut all: HashMap<String, serde_json::Value> =
            serde_json::from_slice(header).map_err(|_| damaged())?;
        all.remove("__metadata__");
        let read = |(name, value)| Ok((name, serde_json::from_value(value).map_err(|_| damaged())?));
        Ok(Self { entries: all.into_iter().map(read).collect::<Result<_, String>>()?, data })
    }

    /// The numbers with this name, which must have this shape.
    pub fn get(&self, name: &str, shape: &[usize]) -> Result<Vec<f32>, String> {
        let entry = self.entries.get(name).ok_or_else(|| format!("the model has no {name}"))?;
        let [start, end] = entry.data_offsets;
        let bytes = self.data.get(start..end).ok_or("the model file is damaged")?;
        let numbers: Vec<f32> = match entry.dtype.as_str() {
            "F16" => bytes.as_chunks().0.iter().map(|b| wide(u16::from_le_bytes(*b))).collect(),
            "F32" => bytes.as_chunks().0.iter().map(|b| f32::from_le_bytes(*b)).collect(),
            other => return Err(format!("numbers of the kind {other} are not supported")),
        };
        if entry.shape != shape || numbers.len() != shape.iter().product::<usize>() {
            return Err(format!("{name} has another shape than expected"));
        }
        Ok(numbers)
    }
}

/// A 16-bit number as a 32-bit one.
fn wide(half: u16) -> f32 {
    let sign = if half & 0x8000 == 0 { 1.0 } else { -1.0 };
    let (power, rest) = (i32::from(half >> 10 & 0x1f), f32::from(half & 0x3ff));
    sign * match power {
        0 => rest * 2_f32.powi(-24),
        31 if rest == 0.0 => f32::INFINITY,
        31 => f32::NAN,
        _ => (1.0 + rest / 1024.0) * 2_f32.powi(power - 15),
    }
}

#[cfg(test)]
mod tests {
    use super::wide;

    #[test]
    fn half_numbers() {
        for (half, number) in
            [(0x0000, 0.0), (0x3c00, 1.0), (0xc000, -2.0), (0x3555, 0.333_251_95), (0x7bff, 65504.0)]
        {
            assert_eq!(wide(half), number);
        }
        assert_eq!(wide(1), 2_f32.powi(-24));
    }
}
