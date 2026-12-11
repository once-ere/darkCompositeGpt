//! DS-B98. Solve a separable frequency projection with both response
//! channels recomputed from the candidate gap at every iteration.

use sl2_temporal_gap_response::{response, Profile};
use std::f64::consts::PI;

const SHELL: f64 = 0.1;
const SHAPE_SCALE: f64 = 0.006;
const Q: f64 = 0.4;
const TRANSFER: f64 = 0.08;
const V: f64 = 2.0 / 3.0;

#[derive(Clone, Copy)]
struct Mesh {
    frequency: u32,
    angle: u32,
    loop_frequency: u32,
}

/// After doing the symmetric xi integral analytically, integrate the
/// zeroth and P-weighted anomalous propagator over the full frequency line.
/// Divide both moments by the low-frequency gap to condition the residual.
fn pair_moments(profile: Profile, panels: u32) -> [f64; 2] {
    let step = PI / (2.0 * f64::from(panels));
    let mut moments = [0.0; 2];
    for i in 0..panels {
        let theta = (f64::from(i) + 0.5) * step;
        let nu = profile.low * theta.tan();
        let delta = profile.gap(nu);
        let energy = nu.hypot(delta);
        let weight =
            (2.0 / PI) * (SHELL / energy).atan() / energy * delta * step / theta.cos().powi(2);
        moments[0] += weight;
        moments[1] += weight * profile.basis(nu);
    }
    moments
}

fn residual([log_a, shape]: [f64; 2], mesh: Mesh) -> ([f64; 2], [f64; 5]) {
    let profile = Profile {
        low: log_a.exp(),
        scale: SHAPE_SCALE,
        shape,
    };
    let screen = response(TRANSFER, Q, profile, mesh.angle, mesh.loop_frequency);
    let [m0, m1] = pair_moments(profile, mesh.frequency);
    let coupling = 0.16 * 3.0 / PI.powi(2);
    (
        [
            coupling * screen[2] * m0 - 1.0,
            coupling * 0.5 * V * V * screen[3] * m1 - shape,
        ],
        screen,
    )
}

fn norm(f: [f64; 2]) -> f64 {
    f[0].abs().max(f[1].abs())
}

/// Solve in log(a) and b/a. Use a centered Jacobian and reject trial
/// steps whose residual norm increases or whose gap shape is negative.
fn solve(mut x: [f64; 2], mesh: Mesh) -> [f64; 2] {
    let step = 1e-4;
    for _ in 0..20 {
        let (f, _) = residual(x, mesh);
        if norm(f) < 1e-11 {
            return x;
        }
        let mut jacobian = [[0.0; 2]; 2];
        for j in 0..2 {
            let mut left = x;
            let mut right = x;
            left[j] -= step;
            right[j] += step;
            let (l, _) = residual(left, mesh);
            let (r, _) = residual(right, mesh);
            for i in 0..2 {
                jacobian[i][j] = (r[i] - l[i]) / (2.0 * step);
            }
        }
        let [[a, b], [c, d]] = jacobian;
        let determinant = a * d - b * c;
        assert!(determinant.abs() > 1e-8);
        let update = [
            (-d * f[0] + b * f[1]) / determinant,
            (c * f[0] - a * f[1]) / determinant,
        ];
        x = (0..10)
            .map(|k| {
                let w = 0.5_f64.powi(k);
                [x[0] + w * update[0], x[1] + w * update[1]]
            })
            .find(|&trial| trial[1] >= 0.0 && norm(residual(trial, mesh).0) < norm(f))
            .expect("Newton update did not reduce the gap residual");
    }
    panic!("gap projection did not converge");
}

fn main() {
    let mut root = [0.01_f64.ln(), 0.2];
    println!("mesh,a,b_over_a,gap_infinity,chi,K_T,D00,W_T,Z_T,residual");
    for (index, mesh) in [
        (512, 48, 512),
        (2048, 96, 1536),
        (8192, 224, 4096),
        (16_384, 448, 8192),
    ]
    .into_iter()
    .enumerate()
    {
        let mesh = Mesh {
            frequency: mesh.0,
            angle: mesh.1,
            loop_frequency: mesh.2,
        };
        root = solve(root, mesh);
        let (f, screen) = residual(root, mesh);
        let a = root[0].exp();
        let [chi, k, d00, wt, z] = screen;
        println!(
            "{index},{a:.13},{:.13},{:.13},{chi:.13},{k:.13},{d00:.13},{wt:.13},{z:.13},{:.3e}",
            root[1],
            a * (1.0 + root[1]),
            norm(f)
        );
    }
    let profile = Profile {
        low: root[0].exp(),
        scale: SHAPE_SCALE,
        shape: root[1],
    };
    println!("omega,gap");
    for i in 0..=40 {
        let omega = 0.06 * f64::from(i) / 40.0;
        println!("{omega:.8},{:.13}", profile.gap(omega));
    }
}
