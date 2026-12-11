//! DS-G97t. Sample the radial law of a plaquette made of four independent
//! damped Haar links, and compare with the limiting product distribution.

use std::f64::consts::PI;

struct Rng(u64);

impl Rng {
    /// SplitMix64 generator with a fixed recorded seed. The shift keeps
    /// uniform values inside (0,1), including for logarithmic transforms.
    fn uniform(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^= z >> 31;
        ((z >> 12) as f64 + 0.5) / (1u64 << 52) as f64
    }
}

/// Propose a gamma variate with density y*exp(-y). Accept with the ratio
/// sqrt(y^2-epsilon^2)/y; the unknown Haar normalization cancels.
fn scaled_link_cosine(eps: f64, rng: &mut Rng) -> f64 {
    loop {
        let y = -(rng.uniform() * rng.uniform()).ln();
        if eps == 0.0 || (y >= eps && rng.uniform() <= (1.0 - (eps / y).powi(2)).sqrt()) {
            return y;
        }
    }
}

/// Compose independent radial factors. 'scale' stores epsilon to the
/// power of the number of links already multiplied.
fn scaled_plaquette(eps: f64, rng: &mut Rng) -> f64 {
    let mut y = scaled_link_cosine(eps, rng);
    let mut scale = eps;
    for _ in 1..4 {
        let z = scaled_link_cosine(eps, rng);
        let x = 2.0 * rng.uniform() - 1.0;
        y = y * z + ((y * y - scale * scale).max(0.0) * (z * z - eps * eps)).sqrt() * x;
        scale *= eps;
    }
    y
}

/// Coupling-independent bound for a compact interval of the unscaled
/// radial cosine under the positive product law.
fn compact_bound(eps: f64, radius: f64) -> f64 {
    (27.0 * PI * PI * eps * eps * radius.sqrt() / 128.0).min(1.0)
}

fn main() {
    let mut rng = Rng(0x51_32_97_0d);
    let count = 1_000_000;
    println!("epsilon,scaled_mean,scaled_second_moment,scaled_cdf_1,scaled_cdf_4,scaled_cdf_16,scaled_cdf_64,compact_cdf_10,compact_bound_10");
    for eps in [0.5_f64, 0.25, 0.125, 0.0625, 0.03125, 0.0] {
        let mut sums = [0.0; 2];
        let mut hits = [0usize; 5];
        let thresholds = [1.0, 4.0, 16.0, 64.0, 10.0 * eps.powi(4)];
        for _ in 0..count {
            let value = scaled_plaquette(eps, &mut rng);
            sums[0] += value;
            sums[1] += value * value;
            for (hit, threshold) in hits.iter_mut().zip(thresholds) {
                *hit += usize::from(value <= threshold);
            }
        }
        let [mean, second] = sums.map(|value| value / count as f64);
        let [p1, p4, p16, p64, compact] = hits.map(|value| value as f64 / count as f64);
        let bound = compact_bound(eps, 10.0);
        assert!(compact <= bound + 0.003);
        if eps == 0.0 {
            // Exact moments of four Gamma(2,1) variates and three U[0,2]
            // factors. The wider tolerance covers the heavy-tailed square.
            assert!((mean - 16.0).abs() < 0.3);
            assert!((second - 3072.0).abs() < 240.0);
        }
        println!(
            "{eps},{mean:.8},{second:.6},{p1:.8},{p4:.8},{p16:.8},{p64:.8},{compact:.8},{bound:.8}"
        );
    }
}
