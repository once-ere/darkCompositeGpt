//! Reflection-positive time covariance for the correlated spatial connection.

/// Covariance of the periodic oscillator with frequency omega on
/// a circle of length one. t is the nonnegative time separation.
fn covariance(omega: f64, t: f64) -> f64 {
    ((-omega * t).exp() + (-omega * (1.0 - t)).exp()) / (2.0 * omega * (-(-omega).exp_m1()))
}

fn main() {
    let t = 0.1_f64;
    let s = 0.25_f64;
    for omega in [1.0_f64, 4.0_f64] {
        let diagonal = covariance(omega, 2.0 * t) * covariance(omega, 2.0 * s);
        let cross = covariance(omega, t + s).powi(2);
        let denom = 2.0 * omega * (-(-omega).exp_m1());
        // The reflected kernel is a two-vector Gram matrix. Its
        // determinant is the square of the corresponding 2x2 minor.
        let minor = (-omega * (t + 0.5 - s)).exp() - (-omega * (s + 0.5 - t)).exp();
        let gram = minor.powi(2) / denom.powi(2);
        assert!((diagonal - cross - gram).abs() < 1e-15);
        assert!(gram > 0.0);
        let h = 0.001;
        let increment = 2.0 * (covariance(omega, 0.0) - covariance(omega, h)) / h;
        println!("omega={omega}: reflected determinant={gram:.15}, scaled increment variance={increment:.12}");
    }
}
