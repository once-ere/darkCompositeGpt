//! Longitudinal response of one neutral opposite-charge paired block.
use super::{Grid, Screen, SHELL};

#[derive(Clone, Copy, Default)]
struct Complex {
    re: f64,
    im: f64,
}

impl Complex {
    fn mul(self, rhs: Self) -> Self {
        Self {
            re: self.re * rhs.re - self.im * rhs.im,
            im: self.re * rhs.im + self.im * rhs.re,
        }
    }

    fn add_scaled(&mut self, value: Self, weight: f64) {
        self.re += value.re * weight;
        self.im += value.im * weight;
    }

    fn distance(self, rhs: Self) -> f64 {
        (self.re - rhs.re).hypot(self.im - rhs.im)
    }
}

struct Response {
    density: Complex,
    mixed: Complex,
    current: Complex,
    bare_current: Complex,
}

fn sample_gap(grid: &Grid, gaps: &[f64], xi: f64) -> f64 {
    let hi = grid.xi.partition_point(|coordinate| *coordinate < xi);
    if hi == 0 {
        gaps[0]
    } else if hi == gaps.len() {
        gaps[hi - 1]
    } else {
        let t = (xi - grid.xi[hi - 1]) / (grid.xi[hi] - grid.xi[hi - 1]);
        gaps[hi - 1] + t * (gaps[hi] - gaps[hi - 1])
    }
}

fn response(grid: &Grid, gaps: &[f64], transfer: f64, z: Complex, n: usize) -> Response {
    let gap_f = Grid::surface(gaps);
    // The central shell stays fixed. Continue the gap by its endpoint value
    // when a shifted internal leg lands outside the grid.
    let span = (SHELL / gap_f).asinh();
    let du = 2.0 * span / n as f64;
    let ny = 480;
    let mut result = Response {
        density: Complex::default(),
        mixed: Complex::default(),
        current: Complex::default(),
        bare_current: Complex::default(),
    };
    let z2 = z.mul(z);
    for i in 0..n {
        let u = -span + (i as f64 + 0.5) * du;
        let xi = gap_f * u.sinh();
        let weight = gap_f * u.cosh() * du / ny as f64;
        for j in 0..ny {
            let y = -1.0 + (2.0 * j as f64 + 1.0) / ny as f64;
            let plus = xi + transfer * y / 2.0;
            let minus = xi - transfer * y / 2.0;
            let dplus = sample_gap(grid, gaps, plus);
            let dminus = sample_gap(grid, gaps, minus);
            let energy = plus.hypot(dplus) + minus.hypot(dminus);
            let upper_angle = dplus.atan2(plus) / 2.0;
            let lower_angle = dminus.atan2(minus) / 2.0;
            let density_vertex = (upper_angle - lower_angle).sin();
            // τ3 is the bare velocity vertex. The gap's momentum derivative
            // supplies an extra τ1 term in the finite-difference current.
            let bare_vertex = -y * (upper_angle + lower_angle).sin();
            let vertex =
                bare_vertex + (dplus - dminus) / transfer * (upper_angle + lower_angle).cos();
            assert!((transfer * vertex - energy * density_vertex).abs() < 3e-16);
            let a = energy * energy - z2.re;
            let denominator = a * a + z2.im * z2.im;
            let resolvent = Complex {
                re: a / denominator,
                im: z2.im / denominator,
            };
            result
                .density
                .add_scaled(resolvent, weight * density_vertex.powi(2) * energy);
            result
                .mixed
                .add_scaled(resolvent.mul(z), weight * vertex * density_vertex);
            // Analytically subtract the ω=0 contact before integrating.
            let subtracted = resolvent.mul(z2);
            result
                .current
                .add_scaled(subtracted, weight * vertex.powi(2) / energy);
            result
                .bare_current
                .add_scaled(subtracted, weight * bare_vertex.powi(2) / energy);
        }
    }
    result
}

pub(super) fn run(curve: bool) {
    let grid = Grid::new(96);
    let (gaps, _) = grid.solve(Screen::Paired, 0.001);
    let gap_f = Grid::surface(&gaps);
    let transfer = 0.75 * gap_f;
    let evaluate = |omega: f64, width: f64, nodes| {
        let z = Complex {
            re: omega * gap_f,
            im: width * gap_f,
        };
        let res = response(&grid, &gaps, transfer, z, nodes);
        let scaled = Complex {
            re: z.re / transfer,
            im: z.im / transfer,
        };
        let mixed_from_density = scaled.mul(res.density);
        let current_from_density = scaled.mul(mixed_from_density);
        let ward = res
            .mixed
            .distance(mixed_from_density)
            .max(res.current.distance(current_from_density));
        assert!(ward < 2e-12, "discrete longitudinal Ward residual: {ward}");
        (
            res.density,
            ward,
            res.bare_current.distance(current_from_density),
        )
    };
    if curve {
        println!("omega,re_density,im_density");
        for i in 0..=120 {
            let omega = i as f64 / 30.0;
            let (p, _, _) = evaluate(omega, 0.03, 800);
            println!("{omega:.9},{:.12e},{:.12e}", p.re, p.im);
        }
        return;
    }
    let (static_r, _, _) = evaluate(0.0, 0.0, 800);
    let (low, ward, bare) = evaluate(1.25, 0.03, 800);
    let (high, high_ward, _) = evaluate(2.4, 0.03, 800);
    let (fine, _, _) = evaluate(2.4, 0.03, 1600);
    assert!(high.distance(fine) < 2e-4);
    assert!(bare > 1e-10, "bare current residual: {bare}");
    println!("DS-B50 Q_over_gap=0.75 width_over_gap=0.03 maximum_ward_residual={:.6e} bare_current_residual={bare:.6e}", ward.max(high_ward));
    println!("DS-B51 static_density={:.12} low_re={:.12} low_im={:.12} high_re={:.12} high_im={:.12} doubled_grid_delta={:.5e}",
        static_r.re, low.re, low.im, high.re, high.im, high.distance(fine));
}
