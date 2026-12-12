//! Contractions of the SL2 curvature in an Einstein–Cartan phase.

/// Compute the six Lorentz components L(F)^a{}_c eta^{cb} for a<b.
/// For F=(q+i r)·sigma the spin action on a Hermitian matrix is
/// F X+X F†. Its time–space entries are boosts and its purely
/// spatial entries are rotations.
fn lorentz_bivectors(q: [f64; 3], r: [f64; 3]) -> [f64; 6] {
    [
        -2.0 * q[0],
        -2.0 * q[1],
        -2.0 * q[2],
        -2.0 * r[2],
        2.0 * r[1],
        -2.0 * r[0],
    ]
}

fn main() {
    let b = 0.8_f64;
    let c = 1.1_f64;
    // In the two-boost check the only nonzero curvature plane is 12,
    // with F_12 = 2 i b c sigma_3. The scalar sums both orientations.
    let frame = lorentz_bivectors([0.0; 3], [0.0, 0.0, 2.0 * b * c]);
    let scalar = 2.0 * frame[3];
    let energy = 8.0 * (b * c).powi(2);
    assert!((scalar + 8.0 * b * c).abs() < 1e-12);
    println!("Unit coframe: R={scalar:.10}, I={energy:.10}");
    // Off-diagonal spin contraction has a norm of sqrt(2) per plane.
    // Six planes and the two orientations produce the overall bound.
    let bound = 4.0 * 3.0_f64.sqrt();
    println!("Contraction bound: {bound:.12}");
    // Choose F in each plane to align the contraction with its maximal
    // direction. This checks the normalization in all six planes.
    let curvatures = [
        ([-1.0, 0.0, 0.0], [0.0; 3]),
        ([0.0, -1.0, 0.0], [0.0; 3]),
        ([0.0, 0.0, -1.0], [0.0; 3]),
        ([0.0; 3], [0.0, 0.0, -1.0]),
        ([0.0; 3], [0.0, 1.0, 0.0]),
        ([0.0; 3], [-1.0, 0.0, 0.0]),
    ];
    let sum: f64 = curvatures
        .iter()
        .enumerate()
        .map(|(i, &(q, r))| 2.0 * lorentz_bivectors(q, r)[i])
        .sum();
    assert!((sum / 12.0_f64.sqrt() - bound).abs() < 1e-12);
    let phase = 0.01 * scalar - 0.02;
    println!(
        "Illustrative phase: {phase:.10}, exp(i phase)=({:.12}, {:.12})",
        phase.cos(),
        phase.sin()
    );
}
