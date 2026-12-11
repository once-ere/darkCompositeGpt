//! Stationary opposite-vector configurations at fixed isotropic curvature.
const COEFFICIENT: i64 = 6;

fn diagonal_gradient(d: [i64; 4], i: usize) -> i64 {
    let others = (0..4).filter(|j| *j != i).map(|j| d[j]);
    4 * COEFFICIENT * others.clone().sum::<i64>() + 24 * others.product::<i64>()
}

fn hessian_exchange(d: [i64; 4], i: usize, j: usize) -> i64 {
    4 * COEFFICIENT
        + 24 * (0..4)
            .filter(|k| *k != i && *k != j)
            .map(|k| d[k])
            .product::<i64>()
}

fn main() {
    let stationary = [1, 1, -1, -1];
    assert!((0..4).all(|i| diagonal_gradient(stationary, i) == 0));
    // Off-diagonal gradients vanish at a diagonal matrix. The Hessian couples
    // each off-diagonal pair f_ij and f_ji with the opposite sign to its
    // corresponding diagonal mixed derivative.
    let mut nonzero_exchange = 0;
    for i in 0..4 {
        for j in i + 1..4 {
            let exchange = hessian_exchange(stationary, i, j);
            assert_eq!(
                exchange,
                if stationary[i] == stationary[j] {
                    48
                } else {
                    0
                }
            );
            if exchange != 0 {
                nonzero_exchange += 1;
            }
        }
    }
    // There are two diagonal 2x2 blocks and two off-diagonal 2x2 blocks
    // with eigenvalues ±48; the other eight directions have zero Hessian.
    assert_eq!(nonzero_exchange, 2);
    let trace: i64 = stationary.iter().sum();
    let trace2: i64 = stationary.iter().map(|x| x.pow(2)).sum();
    let density =
        2 * COEFFICIENT * (trace.pow(2) - trace2) + 24 * stationary.iter().product::<i64>();
    assert_eq!(density, -24);
    if std::env::args().nth(1).as_deref() == Some("--curve") {
        println!("amplitude,aligned,split");
        for i in -65..=65 {
            let x = f64::from(i) / 50.0;
            let quadratic = f64::from(COEFFICIENT as i32) * x.powi(2);
            println!(
                "{x:.4},{:.9},{:.9}",
                24.0 * (quadratic + x.powi(4)),
                -8.0 * quadratic + 24.0 * x.powi(4)
            );
        }
    } else {
        println!("DS-G94 coefficient=6 action_difference=-24 split_hessian_rank=8 negative=4 zero=8 positive=4");
    }
}
