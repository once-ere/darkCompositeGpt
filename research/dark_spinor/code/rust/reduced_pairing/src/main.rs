//! Restricted static pairing source, gap saddle, and anomalous density.
use std::f64::consts::PI;

fn main() {
    // Masses in units of the mediator mass. All shell functionals below
    // are in units of N0*omega_c^2, and x is the gap divided by omega_c.
    let lambda = (5.0 / (2.0*PI*PI)) * (4.0*PI*0.1/3.0) * 5_f64.ln();
    let x = 1.0 / (1.0/lambda).sinh();
    let response = (1.0/x).asinh();
    let f = x*response;
    let root = 1.0_f64.hypot(x);
    let w = -(x*x/(root+1.0)+x*x*response);
    let hs = w+x*x/lambda;
    let anomalous_density_functional = w+2.0*x*f-lambda*f*f;
    let ks_gap = lambda*f;
    let curvature_hs = 2.0/lambda-2.0*(response-1.0/root);
    let composite_curvature = 2.0/(response-1.0/root)-2.0*lambda;
    assert!((hs-anomalous_density_functional).abs() < 1e-13);
    assert!((x-ks_gap).abs() < 1e-13);
    assert!((curvature_hs-2.0/root).abs() < 1e-13);
    assert!(curvature_hs>0.0 && composite_curvature>0.0);
    println!("DS-B06 three static representations agree at the saddle: PASS");
    println!("DS-B07 positive radial curvature={curvature_hs:.12}; projected response={composite_curvature:.12}: PASS");
    println!("Normalized saddle x={x:.12}, f={f:.12}, omega={hs:.12}");
}
