fn width_ratio(alpha: f64, fermion_to_vector_mass: f64) -> f64 {
    let mass_ratio_squared = fermion_to_vector_mass.powi(2);
    let phase_space_squared = (1.0 - 4.0 * mass_ratio_squared).max(0.0);
    (2.0 * alpha / 3.0) * (1.0 + 2.0 * mass_ratio_squared) * phase_space_squared.sqrt()
}

fn main() {
    let alpha = 0.1;
    let open_width = width_ratio(alpha, 0.3);
    assert!((open_width - 118.0 / 1875.0).abs() < 1e-14);
    assert_eq!(width_ratio(alpha, 0.5), 0.0);
    assert_eq!(width_ratio(alpha, 5.0), 0.0);
    println!("DS-G30 one-adjoint tree width at m_d/m_Z=0.3: {open_width:.12}; closed at 5: PASS");
}
