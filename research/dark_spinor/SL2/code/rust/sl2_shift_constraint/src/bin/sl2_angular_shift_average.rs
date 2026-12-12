// DS-G98s. Angular averages for a one-link rapidity majorant with
// independent and locked spectator rotations, in the same Haar convention.
fn angular_means(c: f64) -> (f64, f64) {
    let q = 1.0 + c * c;
    let first = c.asinh() / (c * q.sqrt());
    let second = (1.0 + first) / (2.0 * q);
    (first, second)
}

fn log_radial(x: f64) -> (f64, f64) {
    let c = x.exp();
    let (first, second) = angular_means(c);
    // dC = C dx, and the Haar density in C is sqrt(C^2-1).
    let haar = c * ((c - 1.0) * (c + 1.0)).sqrt();
    (haar * first * first, haar * second)
}

fn integrate(x_max: f64, n: u32, locked: bool) -> f64 {
    // x=x_max*u^2 removes the square-root endpoint of the Haar density.
    let step = 1.0 / f64::from(n);
    (0..n)
        .map(|j| {
            let u = (f64::from(j) + 0.5) * step;
            let (ind, lock) = log_radial(x_max * u * u);
            2.0 * x_max * u * if locked { lock } else { ind }
        })
        .sum::<f64>()
        * step
}

fn main() {
    let total = integrate(32.0, 262_144, false);
    let check = integrate(32.0, 131_072, false);
    assert!((total - check).abs() < 2e-9);
    println!("independent_radial_mass={total:.12}");
    for x in [2.0, 4.0, 8.0, 16.0] {
        println!(
            "log_endpoint={x} independent_pairing={:.12} locked_pairing={:.12} locked_density={:.12}",
            integrate(x, 262_144, false), integrate(x, 262_144, true), log_radial(x).1
        );
    }
    println!("log_C,independent_density,locked_density");
    for i in 0..=80 {
        let x = f64::from(i) / 10.0;
        let (ind, lock) = log_radial(x);
        println!("{x:.4},{ind:.12},{lock:.12}");
    }
}
