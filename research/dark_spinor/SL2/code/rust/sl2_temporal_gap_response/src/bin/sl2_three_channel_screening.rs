// DS-B98b. Reproduce the Ward residual and hard exchange behavior
// while combining the same three spectra used in the inverse.
use sl2_temporal_gap_response::screening_exchange::{
    hard_single_limit, subtracted, ward_residual, CHANNELS,
};
use sl2_temporal_gap_response::spectral_exchange::REFERENCE;

fn main() {
    let l = [0.3, -0.2, 0.1, 0.15];
    let kh = [0.5, -0.2, 0.4, 0.3];
    let q = [0.8, 0.4, 0.1, -0.3];
    let p = std::array::from_fn(|j| l[j] + kh[j]);
    for channel in CHANNELS {
        let e = ward_residual(p, kh, q, 0.5, channel);
        assert!(e < 1e-13);
        println!("ward_residual={e:.3e}");
    }
    let spec = REFERENCE.quadrature(192);
    let masses: [f64; 3] = std::array::from_fn(|j| spec.iter().map(|(_, m)| m[j]).sum());
    let k2 = kh.iter().map(|x| x * x).sum::<f64>();
    let coefficients = CHANNELS.map(|c| hard_single_limit(l, kh, q, 0.5, 0, c));
    println!("asymptotic_single_coefficients={coefficients:.12?}");
    println!(
        "weighted_single_limit={:.12}",
        coefficients
            .into_iter()
            .zip(masses)
            .map(|(v, m)| v * m / k2)
            .sum::<f64>()
    );
    let r = 512.0;
    let k = kh.map(|x| r * x);
    let p = std::array::from_fn(|j| l[j] + k[j]);
    println!(
        "r=512 channel line, single, double: {:.12?}",
        CHANNELS.map(|c| subtracted(p, k, q, 0.5, 0, c).map(|v| r * r * v))
    );
    println!("r,scaled_vertex_single,scaled_vertex_double,scaled_full_prepared");
    for r in [8.0_f64, 16.0, 32.0, 64.0, 128.0, 256.0, 512.0] {
        let k = kh.map(|x| r * x);
        let p = std::array::from_fn(|j| l[j] + k[j]);
        let mut out = [0.0; 3];
        for (c, mass) in CHANNELS.into_iter().zip(masses) {
            let [line, single, double] = subtracted(p, k, q, 0.5, 0, c);
            // Replace K^2 D(K^2) by its limiting mass for this
            // angular-ray diagnostic, not for the integrated response.
            let f = r * r * mass / k2;
            out[0] += f * single;
            out[1] += f * double;
            out[2] += f * (line + double);
        }
        println!("{r:.0},{:.12},{:.12},{:.12}", out[0], out[1], out[2]);
    }
}
