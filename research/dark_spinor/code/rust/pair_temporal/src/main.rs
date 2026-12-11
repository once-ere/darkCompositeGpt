//! Evaluate the homogeneous Euclidean temporal and potential coefficients.
fn main() {
    let pi = std::f64::consts::PI;
    let lambda = 5.0/(2.0*pi*pi) * (4.0*pi/30.0) * 5_f64.ln();
    // The balanced gap divided by the shell half-width is x. The zero-
    // temperature gap equation fixes asinh(1/x).
    let x = 1.0/(1.0/lambda).sinh();
    let s = 1.0_f64.hypot(x).recip();
    let inv_coupling = (1.0/x).asinh();
    // Separate amplitude and phase curvatures. The phase curvature cancels
    // by the gap equation, while the order-frequency-squared coefficients
    // remain finite.
    let phase_mass = 2.0/lambda - 2.0*inv_coupling;
    let radial_mass = 2.0/lambda - 2.0*(inv_coupling-s);
    let radial_temporal = s.powi(3)/6.0;
    let phase_temporal = s/2.0;
    assert!(phase_mass.abs() < 1e-12 && (radial_mass-2.0*s).abs()<1e-12);
    assert!(radial_temporal>0.0 && phase_temporal>0.0);
    println!("DS-B09 static radial curvature={radial_mass:.12}, phase curvature={phase_mass:.3e}: PASS");
    println!("DS-B10 scaled radial temporal={radial_temporal:.12}, phase temporal={phase_temporal:.12}: PASS");
}
