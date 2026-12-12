//! Gaussian composite variance under simultaneous mesh and spatial heat removal.

use std::f64::consts::{PI, TAU};

use sl2_temporal_gap_response::filtered_composite::weight;
use sl2_temporal_gap_response::spectral_exchange::REFERENCE;

/// Count distinct signed permutations of a sorted spatial triple.
/// Time is summed separately because only the spatial modes are heated.
fn multiplicity(v: [usize; 3]) -> f64 {
    let permutations = if v[0] == v[2] {
        1
    } else if v[0] == v[1] || v[1] == v[2] {
        3
    } else {
        6
    };
    f64::from(permutations << v.iter().filter(|&&x| x != 0).count())
}

fn main() {
    let spectrum = REFERENCE.quadrature(144);
    let total: f64 = spectrum.iter().map(|(_, w)| w[0]).sum();
    let coefficient = total.powi(2) / (4.0 * PI.powi(2) * 9.0);
    println!("Coefficient per unit log min(h^-1,tau^-1/2): {coefficient:.12}");
    for n in [9, 17, 33, 65, 129] {
        let h = TAU / f64::from(n);
        let nmax = ((n - 1) / 2) as usize;
        let heat = [h, h.powi(4), 0.0];
        let dispersion: Vec<f64> = (0..=nmax)
            .map(|j| (2.0 * (0.5 * h * j as f64).sin() / h).powi(2))
            .collect();
        let mut sum = [0.0; 3];
        for a in 0..=nmax {
            for b in a..=nmax {
                for c in b..=nmax {
                    if c == 0 {
                        continue;
                    }
                    let sp = dispersion[a] + dispersion[b] + dispersion[c];
                    let mut temporal_sum = 0.0;
                    for (t, &time) in dispersion.iter().enumerate() {
                        let d: f64 = spectrum.iter().map(|(nu, w)| w[0] / (nu + sp + time)).sum();
                        temporal_sum += if t == 0 { d * d } else { 2.0 * d * d };
                    }
                    let measure = 2.0 * multiplicity([a, b, c]) / (9.0 * TAU.powi(4));
                    for j in 0..3 {
                        sum[j] += measure * temporal_sum * weight(heat[j], sp, sp).powi(2);
                    }
                }
            }
        }
        println!(
            "n={n}: tau=h {0:.12}, tau=h^4 {1:.12}, tau=0 {2:.12}",
            sum[0], sum[1], sum[2]
        );
    }
}
