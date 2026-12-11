//! DS-B99b. Continuous-transfer gap iteration with a piecewise profile
//! through a growing range of outgoing frequency scales.

use sl2_temporal_gap_response::all_transfer::{map, Mesh, SHELL};
use sl2_temporal_gap_response::profile_grid::Tabulated;

/// Update the outgoing-frequency values and the amplitude together.
/// Dividing by R(0) puts the frequency ratios on a common scale.
/// The relaxed update in log(a) uses the slope of the Cooper logarithm.
fn iterate(profile: &mut Tabulated, mesh: Mesh, count: usize, tolerance: f64) {
    for step in 0..count {
        let projected: Vec<_> = profile
            .nodes
            .iter()
            .map(|&w| map(profile, Some(w), mesh))
            .collect();
        let at_zero = projected[0];
        let at_infty = map(profile, None, mesh);
        let deviation = projected
            .iter()
            .zip(&profile.ratios)
            .map(|(a, b)| (a - b).abs())
            .fold((at_infty - profile.limit).abs(), f64::max);
        println!(
            "iteration {step}, gap {:.12e}, node residual {:.7e}",
            profile.low, deviation
        );
        if deviation < tolerance {
            return;
        }
        profile.low *= ((at_zero - 1.0) / 0.045).clamp(-0.8, 0.8).exp();
        profile.nodes = Tabulated::nodes(profile.low, profile.refined);
        for (ratio, image) in profile.ratios.iter_mut().zip(projected) {
            *ratio = 0.3 * *ratio + 0.7 * image / at_zero;
        }
        profile.limit = 0.3 * profile.limit + 0.7 * at_infty / at_zero;
    }
}

fn main() {
    let mut profile = Tabulated::new(SHELL * (-28.638_f64).exp());
    let coarse = Mesh {
        radial: 24,
        frequency: 20,
        momentum: 46,
        response: 22,
    };
    let fine = Mesh {
        radial: 42,
        frequency: 32,
        momentum: 74,
        response: 38,
    };
    iterate(&mut profile, coarse, 18, 0.0004);
    iterate(&mut profile, fine, 11, 0.0004);
    profile.densify();
    let fine = Mesh {
        radial: 50,
        frequency: 39,
        momentum: 86,
        response: 44,
    };
    iterate(&mut profile, fine, 12, 0.0005);
    println!(
        "gap0 {:.13e}, gap_inf_ratio {:.12}",
        profile.low, profile.limit
    );
    println!("omega,profile,residual");
    for &omega in &profile.nodes {
        let rhs = map(&profile, Some(omega), fine);
        let ratio = profile.ratio(omega);
        println!("{omega:.13e},{ratio:.12},{:.12}", rhs - ratio);
    }
    println!(
        "infinite_frequency_residual {:.12}",
        map(&profile, None, fine) - profile.limit
    );
    println!("off_grid_omega,profile,output,residual");
    for omega in [
        10.0 * profile.low,
        1000.0 * profile.low,
        0.0006,
        0.009,
        0.024,
        0.052,
        0.125,
        0.275,
        0.73,
        1.5,
    ] {
        let rhs = map(&profile, Some(omega), fine);
        let ratio = profile.ratio(omega);
        println!("{omega:.13e},{ratio:.12},{rhs:.12},{:.12}", rhs - ratio);
    }
}
