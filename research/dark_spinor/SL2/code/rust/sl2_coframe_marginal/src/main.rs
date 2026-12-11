//! DS-G97w. Demonstrate marginalization with two coframes and two links.

fn main() {
    // The two choices of link have equal probability and opposite phases,
    // so the imaginary parts cancel in each coframe sector of this example.
    let phases = [0.0, std::f64::consts::PI / 3.0];
    let conditional = phases.map(|theta| (theta.cos() + (-theta).cos()) / 2.0);
    let z = (conditional[0] + conditional[1]) / 2.0;
    let weights = conditional.map(|factor| factor / (2.0 * z));

    // The orthonormal frame signature is (+,-,-,-). A coframe with equal
    // spatial scale s has g_11 = -s^2, giving these two metric components.
    let metric = [-1.0, -4.0];
    let mean = weights.iter().zip(metric).map(|(p, g)| p * g).sum::<f64>();
    assert!((weights[0] - 2.0 / 3.0).abs() < 1e-15);
    assert!((weights[1] - 1.0 / 3.0).abs() < 1e-15);
    assert!((mean + 2.0).abs() < 1e-15);
    println!("phase factors: {:.12?}", conditional);
    // The signed link distinguishes the phases even when they sum to the
    // same marginal. Compute the imaginary part of the connected mixed test.
    let signed_b = phases[1].sin() / (2.0 * z);
    let mixed = signed_b * (1.0 - weights[1]);
    assert!((mixed - 2.0 * 3.0_f64.sqrt() / 9.0).abs() < 1e-15);
    println!("mixed connected test: {mixed:.12} i");
    println!("normalizer: {z:.12}");
    println!("coframe marginal: {:.12?}", weights);
    println!("mean spatial metric component: {mean:.12}");
}
