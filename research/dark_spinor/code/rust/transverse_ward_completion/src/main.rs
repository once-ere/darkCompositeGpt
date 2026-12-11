// DS-B77. An absolutely summable two-pole ring with transverse ambiguity.
use std::f64::consts::PI;

const TEMPERATURE: f64 = 0.006;
const ENERGY: f64 = 0.18;
const FORM_SCALE: f64 = 0.15;

// For fermion index n, omega_n=(2n+1) pi T. The product of two such even
// propagator factors gives the scalar current-response loop.
fn pole(index: i32) -> f64 {
    let frequency = (2 * index + 1) as f64 * PI * TEMPERATURE;
    1.0 / (frequency * frequency + ENERGY * ENERGY)
}

fn main() {
    let limit = 1024;
    // Both omitted frequency tails are bounded by a constant times the
    // fourth inverse power of the index. Integrating that bound gives the
    // inverse-cube truncation error.
    let tail_bound =
        8.0 * TEMPERATURE / (3.0 * (2.0 * PI * TEMPERATURE).powi(4) * (limit as f64 - 0.5).powi(3));
    println!("m,ring_truncated,ring_infinite,tail_bound,screening_bare,screening_modified");
    for boson in [1, 4, 16] {
        let nu = 2.0 * PI * TEMPERATURE * boson as f64;
        let sum = TEMPERATURE
            * (-limit..limit)
                .map(|index| pole(index) * pole(index + boson))
                .sum::<f64>();
        // The infinite sum at nonzero boson index evaluates to the two-
        // energy Fermi occupation difference divided by the transferred-
        // energy denominator.
        let exact = (ENERGY / (2.0 * TEMPERATURE)).tanh()
            / (ENERGY * (nu * nu + 4.0 * ENERGY * ENERGY));
        assert!(exact >= sum && exact - sum < tail_bound);
        // Multiply each current insertion by the same smooth transverse
        // form factor. Two vertex insertions square that multiplier in the
        // inverse screened propagator.
        let transverse_multiplier = 1.0 + 0.25 * (-(nu / FORM_SCALE).powi(2)).exp();
        let bare = 1.0 / (1.0 + exact);
        let modified = 1.0 / (1.0 + exact * transverse_multiplier.powi(2));
        assert!(modified < bare);
        println!("{boson},{sum:.10},{exact:.10},{tail_bound:.4e},{bare:.10},{modified:.10}");
    }
}
