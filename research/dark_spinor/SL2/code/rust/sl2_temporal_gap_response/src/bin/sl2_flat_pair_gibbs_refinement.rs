//! Replay the smoothed quartic rate and lattice refinement bounds.

use std::f64::consts::TAU;

use sl2_temporal_gap_response::flat_pair::heat_variances;

fn main() {
    let t = 0.25;
    let coupling = 0.2;
    let continuum = heat_variances(t, None, 18);
    // The nonzero-mode Gaussian has independent real amplitude and phase.
    // Wick's formula yields the quartic moment without sampling.
    let report = |label: &str, [a, b]: [f64; 2]| {
        let mean_action = TAU.powi(4) * (3.0 * a * a + 2.0 * a * b + 3.0 * b * b);
        println!("{label}: v_sigma={a:.12}, v_pi={b:.12}, E[S4]={mean_action:.12}, Jensen lower bound={:.12e}",
            (-coupling * mean_action).exp());
    };
    for n in [9, 17, 33, 65] {
        let values = heat_variances(t, Some(n), 0);
        assert!(values[0] > continuum[0] && values[1] > continuum[1]);
        report(&format!("n={n}"), values);
    }
    report("continuum", continuum);
    let smaller_sum = heat_variances(t, None, 14);
    assert!(continuum
        .into_iter()
        .zip(smaller_sum)
        .all(|(a, b)| (a - b).abs() < 1e-14));
}
