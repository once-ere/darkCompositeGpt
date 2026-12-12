//! Scaled singular-value diagnostics for noncompact SL(2,C) links.

use sl2_temporal_gap_response::quadrature::half_line;

fn main() {
    for epsilon in [1.0_f64, 0.1, 0.01, 0.001] {
        let mut moments = [0.0; 4];
        // y=epsilon cosh(r)=epsilon+u² removes the square-root endpoint.
        for (u, w) in half_line(52, &[0.0, 0.125, 0.5, 1.0, 2.0, 4.0, 8.0]) {
            let y = epsilon + u * u;
            let root = u * (2.0 * epsilon + u * u).sqrt();
            let weight = w * 2.0 * u * root * (-y).exp();
            let large = y + root;
            // The small singular value squared is y-sqrt(y²-epsilon²).
            // Use the exact product to avoid subtracting close numbers.
            let small = epsilon * epsilon / large;
            assert!((large * small / (epsilon * epsilon) - 1.0).abs() < 3e-16);
            moments[0] += weight;
            moments[1] += weight * large;
            moments[2] += weight * small;
            moments[3] += weight * 2.0 * y;
        }
        println!("eps={epsilon:.3}: scaled norm²={:.12}, large²={:.12}, small²/eps²={:.12}, det epsilon={epsilon:.3}",
            moments[3]/moments[0],moments[1]/moments[0],moments[2]/(moments[0]*epsilon*epsilon));
    }
}
