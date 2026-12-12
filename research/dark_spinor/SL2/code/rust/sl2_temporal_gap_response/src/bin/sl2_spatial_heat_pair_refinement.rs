//! Reflection and four-dimensional refinement checks for spatial heat smoothing.

use std::f64::consts::TAU;

use sl2_temporal_gap_response::spectral_exchange::REFERENCE;

/// Periodic Green kernel at a time separation within the period.
/// The lattice dispersion follows from the constant-coefficient
/// time-difference recurrence, with the source normalized by 1/h.
fn time_kernel(omega: f64, h: f64, t: f64) -> f64 {
    if !omega.is_finite() {
        return 0.0;
    }
    let (energy, amplitude) = if h == 0.0 {
        (omega, 0.5 / omega)
    } else {
        let x = 0.5 * h * omega;
        (2.0 * x.asinh() / h, 0.5 / (omega * x.hypot(1.0)))
    };
    amplitude * ((-energy * t).exp() + (-energy * (TAU - t)).exp()) / (-(-energy * TAU).exp_m1())
}

/// Sum all spatial modes for the lattice. The continuum replay uses a
/// finite componentwise truncation of an exponentially convergent sum.
/// The spatially constant modes are omitted at every time.
fn variance(n: Option<usize>, radius: usize, t: f64) -> [f64; 2] {
    let spectrum = REFERENCE.quadrature(144);
    let h = n.map(|side| TAU / side as f64).unwrap_or(0.0);
    let bound = n.map(|side| (side - 1) / 2).unwrap_or(radius) as i32;
    let dispersion = |j: i32| {
        if h == 0.0 {
            f64::from(j).powi(2)
        } else {
            (2.0 * (0.5 * h * f64::from(j)).sin() / h).powi(2)
        }
    };
    let mut out = [0.0; 2];
    for a in -bound..=bound {
        for b in -bound..=bound {
            for c in -bound..=bound {
                if a == 0 && b == 0 && c == 0 {
                    continue;
                }
                let spatial = dispersion(a) + dispersion(b) + dispersion(c);
                let prefactor = (-2.0 * t * spatial).exp() / (3.0 * TAU.powi(3));
                for &(nu, w) in &spectrum {
                    let green = time_kernel((nu + spatial).sqrt(), h, 0.0);
                    for j in 0..2 {
                        out[j] += prefactor * w[j] * green;
                    }
                }
            }
        }
    }
    out
}

fn main() {
    for n in [9, 17, 33, 65] {
        let out = variance(Some(n), 0, 0.25);
        println!("n={n}: v_sigma={:.12}, v_pi={:.12}", out[0], out[1]);
    }
    let out = variance(None, 14, 0.25);
    println!("continuum: v_sigma={:.12}, v_pi={:.12}", out[0], out[1]);

    // Direct temporal Fourier sum for one spectral mass at three reflected
    // points. Compare every matrix entry with the positive kernel formula.
    let n = 9_i32;
    let h = TAU / f64::from(n);
    let omega = 2.0_f64.sqrt();
    let times = [h, 2.0 * h, 3.0 * h];
    let coefficients = [1.0, -2.0, 0.7];
    let mut quadratic = 0.0;
    for (i, &ti) in times.iter().enumerate() {
        for (j, &tj) in times.iter().enumerate() {
            let s = ti + tj;
            let direct: f64 = (-4..=4)
                .map(|k| {
                    let k = f64::from(k);
                    (k * s).cos() / (omega * omega + (2.0 * (0.5 * h * k).sin() / h).powi(2))
                })
                .sum::<f64>()
                / TAU;
            let closed = time_kernel(omega, h, s);
            assert!((direct - closed).abs() < 2e-15);
            quadratic += coefficients[i] * coefficients[j] * closed;
        }
    }
    assert!(quadratic > 0.0);
    println!("Reflected positive quadratic form at n=9, omega²=2: {quadratic:.12}");
}
