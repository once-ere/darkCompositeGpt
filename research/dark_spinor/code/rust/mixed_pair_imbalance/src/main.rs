use std::{env, f64::consts::PI};

fn gap_integral(gap: f64, mismatch: f64) -> f64 {
    if gap == 0.0 {
        return -mismatch.ln();
    }
    let blocked_edge = (mismatch.powi(2) - gap.powi(2)).max(0.0).sqrt();
    (1.0 / gap).asinh() - (blocked_edge / gap).asinh()
}

fn gapless_gap(mismatch: f64, reciprocal_coupling: f64) -> f64 {
    let mut low = 0.0;
    let mut high = mismatch;
    for _ in 0..52 {
        let mid = (low + high) / 2.0;
        if gap_integral(mid, mismatch) < reciprocal_coupling {
            low = mid;
        } else {
            high = mid;
        }
    }
    (low + high) / 2.0
}

fn potential(gap: f64, mismatch: f64, reciprocal_coupling: f64) -> f64 {
    // Subtract the normal state at the same mismatch and keep the finite
    // shell edge. This form avoids subtracting nearly equal order-one terms.
    let square = gap.powi(2);
    let edge = 1.0_f64.hypot(gap);
    let blocked = if mismatch > gap {
        let boundary = (mismatch.powi(2) - square).sqrt();
        mismatch * boundary - square * (boundary / gap).asinh()
    } else {
        0.0
    };
    square * (reciprocal_coupling - (1.0 / gap).asinh() - 1.0 / (edge + 1.0)) - blocked
        + mismatch.powi(2)
}

fn main() {
    let reciprocal_coupling = 3.0 * PI / 5.0_f64.ln();
    let paired_gap = 1.0 / reciprocal_coupling.sinh();
    let normal_spinodal = (-reciprocal_coupling).exp();
    let crossing = paired_gap / (1.0_f64.hypot(paired_gap) + 1.0).sqrt();
    assert!(normal_spinodal < crossing && crossing < paired_gap);

    if env::args().nth(1).as_deref() == Some("--curve") {
        println!("mismatch_over_gap,paired,normal,gapless");
        for i in 0..=160 {
            let ratio = f64::from(i) / 160.0;
            let mismatch = ratio * paired_gap;
            let paired = potential(paired_gap, mismatch, reciprocal_coupling) / paired_gap.powi(2);
            if (normal_spinodal..paired_gap).contains(&mismatch) {
                let gapless = gapless_gap(mismatch, reciprocal_coupling);
                let unstable =
                    potential(gapless, mismatch, reciprocal_coupling) / paired_gap.powi(2);
                println!("{ratio:.6},{paired:.11},0,{unstable:.11}");
            } else {
                println!("{ratio:.6},{paired:.11},0,nan");
            }
        }
        return;
    }

    let mismatch = 0.6 * paired_gap;
    let gapless = gapless_gap(mismatch, reciprocal_coupling);
    let boundary = (mismatch.powi(2) - gapless.powi(2)).sqrt();
    let curvature = -2.0 * (mismatch / boundary - 1.0 / 1.0_f64.hypot(gapless));
    assert!(gapless < mismatch && curvature < 0.0);
    assert!(potential(paired_gap, crossing, reciprocal_coupling).abs() < 1e-14);
    println!(
        "DS-B28 paired_gap={paired_gap:.12} crossing={crossing:.12} ratio={:.12}",
        crossing / paired_gap
    );
    println!("DS-B29 normal_spinodal={normal_spinodal:.12} gapless_gap={gapless:.12} curvature={curvature:.12}");
}
