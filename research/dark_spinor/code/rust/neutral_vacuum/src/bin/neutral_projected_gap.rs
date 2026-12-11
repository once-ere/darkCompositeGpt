//! Sufficient gap bound in one instantaneous pseudoscalar projection.
use std::f64::consts::PI;

const ALPHA: f64 = 0.1;
const CUTOFF: f64 = 1.0;

fn weights(mass: f64) -> [f64; 2] {
    let end = CUTOFF / CUTOFF.hypot(mass);
    let massless = (CUTOFF / mass).asinh();
    let delta = mass * mass - 1.0;
    let remainder = if delta < 0.0 {
        let root = (-delta).sqrt();
        (root * end).atanh() / root
    } else if delta > 0.0 {
        let root = delta.sqrt();
        (root * end).atan() / root
    } else {
        end
    };
    let scale = 4.0 * ALPHA / (3.0 * PI);
    [4.0 * scale * (massless - remainder), 2.0 * scale * massless]
}

fn simpson(integrand: impl Fn(f64) -> f64) -> f64 {
    let panels = 4096;
    let mut total = integrand(0.0) + integrand(1.0);
    for i in 1..panels {
        let weight = if i % 2 == 0 { 2.0 } else { 4.0 };
        total += weight * integrand(f64::from(i) / f64::from(panels));
    }
    total / (3.0 * f64::from(panels))
}

fn row(p: f64, mass: f64) -> f64 {
    let split = |width: f64, side: f64| {
        if width == 0.0 {
            return 0.0;
        }
        simpson(|x| {
            if x == 0.0 {
                return 0.0;
            }
            let delta = width * x * x;
            let k = p + side * delta;
            if k <= 0.0 {
                return 0.0;
            }
            let spread = 4.0 * p * k;
            let massive = (spread / (1.0 + delta * delta)).ln_1p() / spread;
            let massless = (spread / (delta * delta)).ln_1p() / spread;
            2.0 * width * x * k * k / k.hypot(mass) * (4.0 * massive + 2.0 * massless)
        })
    };
    4.0 * ALPHA / (3.0 * PI) * (split(p, -1.0) + split(CUTOFF - p, 1.0))
}

fn main() {
    for mass in [0.1_f64, 1.0, 5.0] {
        let [massive, massless] = weights(mass);
        let center = massive + massless;
        let direct_massive =
            16.0 * ALPHA / (3.0 * PI) * simpson(|x| x * x / (x.hypot(mass) * (1.0 + x * x)));
        assert!((massive - direct_massive).abs() < 1e-12);
        assert!(center < 1.0 && massive > 0.0 && massless > 0.0);
        println!("DS-G66 bare_mass={mass:.1} massive={massive:.12} massless={massless:.12} row_norm={center:.12}");
        let off_center = row(0.5, mass);
        for p in [0.05, 0.10, 0.25, 0.5, 0.75, 1.0] {
            assert!(row(p, mass) < center);
        }
        println!(
            "DS-G67 bare_mass={mass:.1} row_at_half={off_center:.12} contraction_margin={:.12}",
            1.0 - center
        );
    }
}
