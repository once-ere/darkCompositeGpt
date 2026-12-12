//! Subtracted current-loop integrand with one internal exchange.

use crate::dirac_algebra::{Clifford, Momentum};

/// The neutral pair amplitudes and the transverse vector exchange.
#[derive(Clone, Copy)]
pub enum Channel {
    Amplitude,
    Phase,
    Vector,
}
pub const CHANNELS: [Channel; 3] = [Channel::Amplitude, Channel::Phase, Channel::Vector];
type Jet = [Clifford; 3];

fn shifted(p: Momentum, q: Momentum, a: f64) -> Momentum {
    std::array::from_fn(|j| p[j] + a * q[j])
}
fn line(p: Momentum, m: f64) -> Clifford {
    let d = m * m + p.iter().map(|x| x * x).sum::<f64>();
    (Clifford::basis(0, m) - Clifford::vector(p)) * (1.0 / d)
}
fn jet(s: Clifford, q: Momentum) -> Jet {
    let g = Clifford::vector(q);
    let k = -s * g * s;
    [s, k, -k * g * s]
}
fn multiply(a: Jet, b: Jet) -> Jet {
    std::array::from_fn(|j| {
        (0..=j)
            .map(|i| a[i] * b[j - i])
            .fold(Clifford::default(), |x, y| x + y)
    })
}

fn exchange(c: Channel, k: Momentum, x: Clifford) -> Clifford {
    match c {
        Channel::Amplitude => x,
        Channel::Phase => x.pseudoscalar_pair(),
        Channel::Vector => {
            let k2 = k.iter().map(|x| x * x).sum::<f64>();
            let kslash = Clifford::vector(k);
            let a = (0..4)
                .map(|i| {
                    let g = Clifford::basis(1 << i, 1.0);
                    g * x * g
                })
                .fold(Clifford::default(), |u, v| u + v);
            a - kslash * x * kslash * (1.0 / k2)
        }
    }
}

// Use the exact coefficients of the Taylor jet in a scalar transfer
// parameter. With zero direction this also evaluates the ordinary value.
fn prepared(
    t: f64,
    dir: Momentum,
    p: Momentum,
    k: Momentum,
    q: Momentum,
    m: f64,
    axis: usize,
    c: Channel,
) -> [[f64; 3]; 3] {
    let pplus = shifted(p, q, t / 2.0);
    let pminus = shifted(p, q, -t / 2.0);
    let pdir = dir.map(|x| x / 2.0);
    let mdir = pdir.map(|x| -x);
    let splus = jet(line(pplus, m), pdir);
    let sminus = jet(line(pminus, m), mdir);
    let lplus = jet(line(shifted(pplus, k, -1.0), m), pdir);
    let lminus = jet(line(shifted(pminus, k, -1.0), m), mdir);
    let z = line(k.map(|x| -x), m);
    let v = Clifford::basis(1 << axis, 1.0);
    let sig = |mut jet: Jet, p0, dp| {
        jet[0] = jet[0] - z + z * Clifford::vector(p0) * z;
        jet[1] = jet[1] + z * Clifford::vector(dp) * z;
        jet.map(|x| -exchange(c, k, x))
    };
    let dp = multiply(multiply(splus, sig(lplus, pplus, pdir)), splus).map(|x| -x);
    let dm = multiply(multiply(sminus, sig(lminus, pminus, mdir)), sminus).map(|x| -x);
    let line_plus = multiply(dp.map(|x| v * x * v), sminus);
    let line_minus = multiply(splus.map(|x| v * x * v), dm);

    let w = multiply(lplus.map(|x| x * v), lminus);
    let u = multiply(sminus.map(|x| x * v), splus);
    let u0 = line(k, m) * v * line(k, m);
    let w0 = z * v * z;
    let xw = w.map(|x| exchange(c, k, x));
    let base = multiply(xw, u);
    std::array::from_fn(|i| {
        let vertex = base[i] - exchange(c, k, w0) * u[i];
        [
            (line_plus[i] + line_minus[i]).trace(),
            vertex.trace(),
            (vertex - xw[i] * u0).trace(),
        ]
    })
}

/// Return the line sum, the vertex with one inner subtraction, and
/// the vertex with both overlapping inner subtractions. The outer
/// transfer Taylor polynomial of degree two has been removed from
/// each entry. Multiply by the scalar covariance in the chosen channel.
pub fn subtracted(
    p: Momentum,
    k: Momentum,
    q: Momentum,
    m: f64,
    axis: usize,
    c: Channel,
) -> [f64; 3] {
    let at_q = prepared(1.0, [0.0; 4], p, k, q, m, axis, c)[0];
    let at_zero = prepared(0.0, q, p, k, q, m, axis, c);
    std::array::from_fn(|i| at_q[i] - at_zero.iter().map(|r| r[i]).sum::<f64>())
}

/// Pointwise Ward check for the line terms and the matched vertex.
pub fn ward_residual(p: Momentum, k: Momentum, q: Momentum, m: f64, c: Channel) -> f64 {
    let pp = shifted(p, q, 0.5);
    let pm = shifted(p, q, -0.5);
    let sp = line(pp, m);
    let sm = line(pm, m);
    let z = line(k.map(|x| -x), m);
    let sig = |r| {
        -exchange(
            c,
            k,
            line(shifted(r, k, -1.0), m) - z + z * Clifford::vector(r) * z,
        )
    };
    let dp = -sp * sig(pp) * sp;
    let dm = -sm * sig(pm) * sm;
    let probe = Clifford::vector(q);
    let v = exchange(
        c,
        k,
        line(shifted(pp, k, -1.0), m) * probe * line(shifted(pm, k, -1.0), m) - z * probe * z,
    );
    (dp * probe * sm + sp * probe * dm + sp * v * sm - dm + dp).max_norm()
}

/// Limit of the once-prepared trace times r^2 along K=r*direction
/// with L fixed, after the external Taylor subtraction. This leaves
/// out the scalar covariance and measures the missing subtraction.
pub fn hard_single_limit(
    l: Momentum,
    direction: Momentum,
    q: Momentum,
    m: f64,
    axis: usize,
    c: Channel,
) -> f64 {
    let v = Clifford::basis(1 << axis, 1.0);
    let dir = q.map(|x| x / 2.0);
    let z = line(l, m);
    let taylor = multiply(jet(z, dir).map(|x| x * v), jet(z, dir.map(|x| -x)));
    let rem = line(shifted(l, q, 0.5), m) * v * line(shifted(l, q, -0.5), m)
        - taylor.into_iter().fold(Clifford::default(), |x, y| x + y);
    let nn = direction.iter().map(|x| x * x).sum::<f64>();
    let high = -Clifford::vector(direction) * (1.0 / nn);
    (exchange(c, direction, rem) * high * v * high).trace()
}
