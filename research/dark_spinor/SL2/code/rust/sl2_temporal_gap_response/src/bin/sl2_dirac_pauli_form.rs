//! DS-B99l. The transverse on-shell Pauli term in a flat Dirac
//! reference, including removal of the photon-mass regulator.

use sl2_temporal_gap_response::quadrature::gauss;

/// Return 8 pi² F2/g² with the physical fermion mass set to one.
/// u is the sum of the two fermion Feynman parameters; x splits it
/// between the legs. The triangle Jacobian is u.
fn normalized(s: f64, photon_mass: f64, n: usize) -> f64 {
    let mesh = gauss(n, 0.0, 1.0);
    let mut total = 0.0;
    for &(u, wu) in &mesh {
        for &(x, wx) in &mesh {
            total += 2.0 * wu * wx * u * u * (1.0 - u)
                / (u * u * (1.0 + s * x * (1.0 - x)) + photon_mass.powi(2) * (1.0 - u));
        }
    }
    total
}

/// Closed form after the photon mass is removed. asinh is better
/// conditioned than atanh near unit argument at large s.
fn analytic(s: f64) -> f64 {
    if s == 0.0 {
        return 1.0;
    }
    let q = s.sqrt();
    4.0 * (q / 2.0).asinh() / (q * (s + 4.0).sqrt())
}

fn main() {
    for s in [0.0, 1.0, 4.0, 16.0, 64.0] {
        let exact = analytic(s);
        assert!((normalized(s, 0.0, 128) - exact).abs() < 2e-11);
        println!("transfer {s:4}: normalized massless form factor {exact:.12}");
    }
    for mass in [0.4, 0.2, 0.1, 0.05, 0.025] {
        println!(
            "photon mass {mass}: normalized form factor at s=4 {:.12}",
            normalized(4.0, mass, 128)
        );
    }
    println!("transfer_squared,pauli_massless,pauli_mass_point_two");
    for j in 0..=78 {
        let s = 0.01 * (10_000.0_f64).powf(f64::from(j) / 78.0);
        println!("{s:.10},{:.12},{:.12}", analytic(s), normalized(s, 0.2, 64));
    }
}
