//! DS-G98a. Check examples used to teach tangent fibers, dual frames,
//! and marginalization in the revised SL2 guide.

fn dot(x: [i32; 2], y: [i32; 2]) -> i32 {
    x[0] * y[0] + x[1] * y[1]
}

fn main() {
    // At a point p on the unit circle, a tangent vector is perpendicular
    // to p. The velocity tangent at the first point is normal at the second.
    let p = [1, 0];
    let q = [0, 1];
    let tangent_p = [0, 1];
    let tangent_q = [-1, 0];
    assert_eq!(dot(p, tangent_p), 0);
    assert_eq!(dot(q, tangent_q), 0);
    assert_eq!(dot(q, tangent_p), 1);
    println!("Circle tangents at (1,0) and (0,1): {tangent_p:?}, {tangent_q:?}");
    println!(
        "Dot of the first tangent with the second point: {}",
        dot(q, tangent_p)
    );

    // The frame vectors are (1/2,0) and (0,1). The row covectors
    // (2,0) and (0,1) return the corresponding basis coefficients.
    let coframe = [[2.0, 0.0], [0.0, 1.0]];
    let frame = [[0.5, 0.0], [0.0, 1.0]];
    for (a, covector) in coframe.iter().enumerate() {
        for (b, basis_vector) in frame.iter().enumerate() {
            let value = covector[0] * basis_vector[0] + covector[1] * basis_vector[1];
            assert_eq!(value, f64::from(a == b));
        }
    }
    let coordinate = [1.0, 1.0];
    let components = coframe.map(|e| e[0] * coordinate[0] + e[1] * coordinate[1]);
    assert_eq!(components, [2.0, 1.0]);
    let norm2 = components.iter().map(|x| x * x).sum::<f64>();
    assert_eq!(norm2, 5.0);
    println!("Coframe components: {components:?}, squared length in its metric: {norm2}");
    // The entries of the two rows are complex conjugates within a row.
    // Compute their real row masses and normalize at the very end.
    let row_mass = [0.5, 0.5 * (std::f64::consts::PI / 3.0).cos()];
    let normalized = row_mass.map(|x| x / row_mass.iter().sum::<f64>());
    assert!((normalized[0] - 2.0 / 3.0).abs() < 1e-15);
    assert!((normalized[1] - 1.0 / 3.0).abs() < 1e-15);
    println!(
        "Row masses: {:.12?}. Normalized: {:.12?}",
        row_mass, normalized
    );
}
