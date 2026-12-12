// DS-G98u. Replay the finite-mesh volume cumulants for a Fourier
// test and the limiting complex characteristic functions.
use std::f64::consts::PI;

const VOL_VAR: f64 = 15.0;
const CURV_VAR: f64 = 73728.0;

fn main() {
    // The volume is a product of independent chi lengths of degrees
    // 1,2,3,4. The third moment of chi_j is (j+1) times its mean.
    let means = [
        (2.0 / PI).sqrt(),
        (PI / 2.0).sqrt(),
        2.0 * (2.0 / PI).sqrt(),
        0.75 * (2.0 * PI).sqrt(),
    ];
    let mean = means.into_iter().product::<f64>();
    let m2 = f64::from((1..=4).product::<u32>());
    let m3 = mean * f64::from((2..=5).product::<u32>());
    let third = m3 - 3.0 * mean * m2 + 2.0 * mean.powi(3);
    assert!((third - 198.0).abs() < 1e-12);
    println!(
        "volume_mean={mean:.12} volume_variance={:.12} third_cumulant={third:.12}",
        m2 - mean * mean
    );

    // The test depends on one coordinate. Three other lattice sums
    // cancel the corresponding factors of the unit-torus cell volume.
    for n in [4, 8, 16, 32, 64] {
        let nf = f64::from(n);
        let (mut f2, mut f3) = (0.0, 0.0);
        for j in 0..n {
            let f = 1.0 + (2.0 * PI * f64::from(j) / nf).cos();
            f2 += f.powi(2) / nf;
            f3 += f.powi(3) / nf;
        }
        println!(
            "n={n} variance={:.12} third_cumulant={:.12}",
            VOL_VAR * f2,
            third * f3 / nf.powi(2)
        );
    }

    // The probe f=t[-a+cos(2 pi x1)/64], g=t[b+sin(2 pi x2)/4]
    // partly cancels the constant tilt a,b when t approaches one.
    let a = 1.0 / 64.0;
    let b = 0.5;
    let linear = CURV_VAR * a * a + VOL_VAR * b * b;
    let norm = linear + CURV_VAR / (2.0 * 64.0_f64.powi(2)) + VOL_VAR / (2.0 * 4.0_f64.powi(2));
    println!("log_characteristic_at_t_1={:.12}", linear - norm / 2.0);
    println!("probe_strength,log_characteristic");
    for j in 0..=80 {
        let t = f64::from(j) / 40.0;
        println!("{t:.6},{:.12}", linear * t - norm * t * t / 2.0);
    }
}
