//! Geometry and indexing shared by the shift and lapse constraints.

/// Totally antisymmetric symbol in three Euclidean spatial directions.
pub fn levi(i: usize, j: usize, k: usize) -> f64 {
    if i == j || i == k || j == k {
        0.0
    } else if (j + 3 - i) % 3 == 1 {
        1.0
    } else {
        -1.0
    }
}

/// The site index is a base-N number with the time digit first.
pub fn forward(site: usize, dir: usize, n: usize) -> usize {
    let place = n.pow(dir as u32);
    if site / place % n + 1 == n {
        site - (n - 1) * place
    } else {
        site + place
    }
}
