//! Heat-smoothed pair covariances on a four-dimensional flat periodic box.

use std::f64::consts::TAU;

use crate::spectral_exchange::REFERENCE;

/// Return [amplitude variance, phase variance] at one point of the
/// smoothed field. The box has side 2π. A lattice uses odd mesh size n
/// and its exact nearest-neighbor Laplacian. The continuum branch sums
/// integer Fourier modes up to a componentwise radius.
pub fn heat_variances(time: f64, mesh: Option<usize>, radius: usize) -> [f64; 2] {
    let limit = mesh.map(|n| (n - 1) / 2).unwrap_or(radius);
    assert!(mesh.is_none_or(|n| n >= 3 && n % 2 == 1));
    let spectrum = REFERENCE.quadrature(128);
    let volume = TAU.powi(4);
    let components = 3.0;
    let dispersion: Vec<_> = (0..=limit)
        .map(|j| {
            if let Some(n) = mesh {
                let spacing = TAU / n as f64;
                4.0 * (0.5 * spacing * j as f64).sin().powi(2) / spacing.powi(2)
            } else {
                (j as f64).powi(2)
            }
        })
        .collect();
    let mut result = [0.0; 2];
    for a in 0..=limit {
        for b in a..=limit {
            for c in b..=limit {
                for d in c..=limit {
                    let mode = [a, b, c, d];
                    if d == 0 {
                        continue;
                    }
                    let mut multiplicity = 24_u32;
                    // Divide by the factorial of each repeated group to
                    // obtain the number of distinct permutations.
                    let mut consecutive = 1;
                    for i in 1..4 {
                        if mode[i] == mode[i - 1] {
                            consecutive += 1;
                            multiplicity /= consecutive;
                        } else {
                            consecutive = 1;
                        }
                    }
                    // Each nonzero coordinate may have either sign.
                    multiplicity <<= mode.iter().filter(|&&v| v != 0).count();
                    let k2: f64 = mode.iter().map(|&j| dispersion[j]).sum();
                    let weight =
                        f64::from(multiplicity) * (-2.0 * time * k2).exp() / (volume * components);
                    for &(nu, spectral) in &spectrum {
                        result[0] += weight * spectral[0] / (k2 + nu);
                        result[1] += weight * spectral[1] / (k2 + nu);
                    }
                }
            }
        }
    }
    result
}
