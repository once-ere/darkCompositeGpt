//! Spatial-only filtered pair-square variances of the Gaussian reference.

use std::collections::BTreeMap;
use std::f64::consts::TAU;

use sl2_temporal_gap_response::filtered_composite::weight;
use sl2_temporal_gap_response::spectral_exchange::REFERENCE;

/// Both spatial inputs must be retained. Group their squared lengths
/// so the temporal sum uses just one covariance evaluation per group.
fn spatial_pairs(outgoing: [i32; 3], cap: i32) -> BTreeMap<(i32, i32), u32> {
    let mut pairs = BTreeMap::new();
    for a in -cap..=cap {
        for b in -cap..=cap {
            for c in -cap..=cap {
                let p = [a, b, c];
                let r = std::array::from_fn::<_, 3, _>(|i| outgoing[i] - p[i]);
                if p == [0; 3] || r == [0; 3] || r.iter().any(|x| x.abs() > cap) {
                    continue;
                }
                let u = p.iter().map(|x| x * x).sum();
                let v = r.iter().map(|x| x * x).sum();
                *pairs.entry((u, v)).or_default() += 1;
            }
        }
    }
    pairs
}

fn main() {
    let tau = 0.25;
    let q3 = [1, 0, 0];
    let pairs = spatial_pairs(q3, 10);
    let spectrum = REFERENCE.quadrature(144);
    let covariance = |s: f64| -> [f64; 2] {
        std::array::from_fn(|j| spectrum.iter().map(|(nu, w)| w[j] / (s + nu)).sum::<f64>() / 3.0)
    };
    // In the Gaussian reference the amplitude and phase have independent
    // squared-field fluctuations. Both use the same spatial filter.
    for cap in [16_i32, 48, 96] {
        for q4 in [0_i32, 1, 4] {
            let mut total = [0.0; 2];
            for (&(u, v), &n) in &pairs {
                let heat = weight(tau, f64::from(u), f64::from(v)).powi(2);
                let mult = 2.0 * f64::from(n) * heat / TAU.powi(4);
                for k0 in -cap..=cap {
                    let r0 = q4 - k0;
                    if r0.abs() <= cap {
                        let a = covariance(f64::from(k0 * k0 + u));
                        let b = covariance(f64::from(r0 * r0 + v));
                        for j in 0..2 {
                            total[j] += mult * a[j] * b[j];
                        }
                    }
                }
            }
            assert!(total[0] > 0.0 && total[1] > 0.0);
            println!(
                "temporal cutoff={cap}, q0={q4}, |qsp|=1: amplitude={:.12}, phase={:.12}",
                total[0], total[1]
            );
        }
    }
}
