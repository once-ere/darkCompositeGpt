fn main() {
    let alpha: f64 = 0.1;
    let reduced_mass_over_zeugon_mass: f64 = 2.5;

    let yukawa_strength = 2.0 * std::f64::consts::SQRT_2 * alpha * reduced_mass_over_zeugon_mass;
    assert!((yukawa_strength * yukawa_strength - 0.5).abs() < 1e-14);
    assert!(yukawa_strength < 1.0);
    println!("DS-B26 massive-only vacuum bound {yukawa_strength:.12} < 1: PASS");

    let coulomb_energy = |orbital_angular_momentum: f64| {
        let principal = orbital_angular_momentum + 1.0;
        -reduced_mass_over_zeugon_mass * alpha.powi(2) / (2.0 * principal.powi(2))
    };
    let s_wave = coulomb_energy(0.0);
    let p_wave = coulomb_energy(1.0);
    assert!((s_wave + 1.0 / 80.0).abs() < 1e-14);
    assert!((p_wave + 1.0 / 320.0).abs() < 1e-14);
    println!("DS-B27 full static Coulomb trial E/m_Z <= {s_wave:.12} (S), {p_wave:.12} (P): PASS");
}
