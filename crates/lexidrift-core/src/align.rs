//! Lines up what was typed with what was asked for, so `teh` counts as one swap and not two errors.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    /// Same character. `t` indexes the target, `y` the typed text.
    Match { t: usize, y: usize },
    /// A different character was typed.
    Wrong { t: usize, y: usize },
    /// Two neighbours typed in the opposite order.
    Swap { t: usize, y: usize },
    /// A target character was not typed. `y` is where it belonged.
    Missed { t: usize, y: usize },
    /// A character that was not asked for. `t` is where it landed.
    Extra { t: usize, y: usize },
}

/// Optimal string alignment (edit distance with neighbour swaps).
///
/// With `prefix`, `typed` is an unfinished attempt: the rest of the target is not counted as missed.
pub fn align(target: &[char], typed: &[char], prefix: bool) -> Vec<Op> {
    let (n, m) = (target.len(), typed.len());
    let mut d = vec![vec![0u32; m + 1]; n + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i as u32;
    }
    for (j, cell) in d[0].iter_mut().enumerate() {
        *cell = j as u32;
    }
    for i in 1..=n {
        for j in 1..=m {
            let diagonal = d[i - 1][j - 1] + u32::from(target[i - 1] != typed[j - 1]);
            let mut best = diagonal.min(d[i - 1][j] + 1).min(d[i][j - 1] + 1);
            if swapped(target, typed, i, j) {
                best = best.min(d[i - 2][j - 2] + 1);
            }
            d[i][j] = best;
        }
    }

    let trace = |i: usize| backtrace(target, typed, &d, i);
    if !prefix {
        return trace(n);
    }
    // An unfinished attempt can stop anywhere in the target. Among the cheapest readings take the one
    // with the most right letters: `bred` for `bread` is a missed a, not a d typed for an a.
    // If that still ties, a repeated last key is a double press; anything else replaced a character.
    let double_press = m > 1 && typed[m - 1] == typed[m - 2];
    let cheapest = (0..=n).map(|i| d[i][m]).min().unwrap_or(0);
    (0..=n)
        .filter(|&i| d[i][m] == cheapest)
        .map(|i| (i, trace(i)))
        .min_by_key(|(i, ops)| {
            let matches: usize = ops
                .iter()
                .map(|op| match op {
                    Op::Match { .. } => 1,
                    Op::Swap { .. } => 2, // Both letters are right, only their order is not.
                    _ => 0,
                })
                .sum();
            (std::cmp::Reverse(matches), if double_press { *i } else { i.abs_diff(m) })
        })
        .map(|(_, ops)| ops)
        .unwrap_or_default()
}

fn swapped(target: &[char], typed: &[char], i: usize, j: usize) -> bool {
    i > 1
        && j > 1
        && target[i - 1] == typed[j - 2]
        && target[i - 2] == typed[j - 1]
        && target[i - 1] != target[i - 2]
}

fn backtrace(target: &[char], typed: &[char], d: &[Vec<u32>], mut i: usize) -> Vec<Op> {
    let mut j = typed.len();
    let mut ops = Vec::new();
    while i > 0 || j > 0 {
        let here = d[i][j];
        if swapped(target, typed, i, j) && here == d[i - 2][j - 2] + 1 {
            (i, j) = (i - 2, j - 2);
            ops.push(Op::Swap { t: i, y: j });
        } else if i > 0 && j > 0 && here == d[i - 1][j - 1] + u32::from(target[i - 1] != typed[j - 1]) {
            (i, j) = (i - 1, j - 1);
            ops.push(if target[i] == typed[j] { Op::Match { t: i, y: j } } else { Op::Wrong { t: i, y: j } });
        } else if j > 0 && here == d[i][j - 1] + 1 {
            j -= 1;
            ops.push(Op::Extra { t: i, y: j });
        } else {
            i -= 1;
            ops.push(Op::Missed { t: i, y: j });
        }
    }
    ops.reverse();
    // In a run of the same letter, the extra one is the last one pressed.
    for i in 1..ops.len() {
        if let (Op::Extra { t, y }, Op::Match { .. }) = (ops[i - 1], ops[i])
            && typed[y] == typed[y + 1]
        {
            ops[i - 1] = Op::Match { t, y };
            ops[i] = Op::Extra { t: t + 1, y: y + 1 };
        }
    }
    ops
}
