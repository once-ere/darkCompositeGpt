// Dimensionless zero-temperature density response in three dimensions.
pub fn lindhard_factor(x: f64) -> f64 {
    if x == 0.0 {
        return 1.0;
    }
    if x == 1.0 {
        return 0.5;
    }
    // At large x the closed formula subtracts two nearly equal terms.
    // Expand the logarithm in inverse powers to preserve relative accuracy.
    if x > 4.0 {
        let inverse_squared = x.recip().powi(2);
        let mut power = inverse_squared;
        let mut sum = 0.0;
        for j in 1..=12 {
            sum += power / f64::from((2 * j - 1) * (2 * j + 1));
            power *= inverse_squared;
        }
        return sum;
    }
    let logarithm = if x < 1.0 {
        (2.0 * x / (1.0 - x)).ln_1p()
    } else {
        (2.0 / (x - 1.0)).ln_1p()
    };
    0.5 + (1.0 - x * x) * logarithm / (4.0 * x)
}

// DS-B93. Scalar Feynman-parameter factor for a linearized gapped patch.
// The argument is (nu^2+d^2)/(4*gap^2), for radial transfer d. The
// expansion avoids subtracting nearly equal terms at small transfer.
pub fn paired_patch_factor(transfer_squared: f64) -> f64 {
    if transfer_squared < 1.0e-3 {
        return 2.0 / 3.0
            + transfer_squared
                * (-8.0 / 15.0
                    + transfer_squared * (16.0 / 35.0 - transfer_squared * 128.0 / 315.0));
    }
    let root = transfer_squared.sqrt();
    (1.0 - root.asinh() / (root * (1.0 + transfer_squared).sqrt())) / transfer_squared
}
