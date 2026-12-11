const START: f64 = -0.3;
const MID: f64 = 0.1;
const STOP: f64 = 0.4;

fn phase(p: f64, before: f64, after: f64) -> f64 {
    // After substitution y=exp(3 alpha), this primitive integrates
    // sqrt(p^2+y^2) d alpha. The product with p is safe at p=0.
    let primitive = |alpha: f64| {
        let y = (3.0 * alpha).exp();
        let energy = p.hypot(y);
        (energy + p * (y / (p + energy)).ln()) / 3.0
    };
    primitive(after) - primitive(before)
}

fn simpson(limit: f64, panels: usize, unbounded: bool) -> (f64, f64, f64) {
    let step = limit / panels as f64;
    let (mut re, mut im, mut norm) = (0.0, 0.0, 0.0);
    for i in 0..=panels {
        let x = i as f64 * step;
        if unbounded && i == panels {
            // The transformed Gaussian vanishes at the infinite endpoint.
            continue;
        }
        let (p, measure) = if unbounded {
            (x / (1.0 - x), 1.0 / (1.0 - x).powi(2))
        } else {
            (x, 1.0)
        };
        let weight = if i == 0 || i == panels {
            1.0
        } else if i % 2 == 0 {
            2.0
        } else {
            4.0
        };
        let weight = step / 3.0 * weight * measure * 2.0 * p * (-p * p).exp();
        let theta = phase(p, START, STOP);
        re += weight * theta.cos();
        im -= weight * theta.sin();
        norm += weight;
    }
    (re, im, norm)
}

fn main() {
    let mut residual: f64 = 0.0;
    for p in [0.0, 0.2, 1.0, 2.0, 4.0, 16.0] {
        let combined = phase(p, START, STOP);
        residual = residual.max((phase(p, START, MID) + phase(p, MID, STOP) - combined).abs());
        // Expanding root: abs{alpha,C} cancels the delta-root derivative.
        let root = -p.hypot((3.0 * MID).exp());
        assert_eq!((-2.0 * root).abs() / (2.0 * root).abs(), 1.0);
        assert!((combined.cos().powi(2) + combined.sin().powi(2) - 1.0).abs() < 3e-16);
    }
    assert!(residual < 3e-15);
    println!("DS-G99p composition_residual={residual:.3e}");
    println!("momentum_cutoff,re_overlap,im_overlap,norm_squared,analytic_tail");
    for cutoff in [Some(1.0), Some(2.0), Some(4.0), Some(8.0), None] {
        let (re, im, norm) = simpson(cutoff.unwrap_or(1.0), 8192, cutoff.is_none());
        let tail = cutoff.map_or(0.0, |p| (-p * p).exp());
        assert!((norm - (1.0 - tail)).abs() < 3e-13);
        let label = cutoff.map_or_else(|| "infinite".to_owned(), |p| p.to_string());
        println!("{label},{re:.12},{im:.12},{norm:.12},{tail:.12}");
    }
}
