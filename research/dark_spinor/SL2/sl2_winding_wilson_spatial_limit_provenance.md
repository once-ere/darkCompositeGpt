# Provenance and replay for spatial smoothing removal in a winding trace

<!-- CLAIMS: C-001 -->
Codex derived and checked this result in darkCompositeGpt on 12 December 2026. The reference mode frequency is $\sqrt{1+|p|^2}(1+\ell^2|p|^2)^2$ for $p=2\pi k$ and spatial smoothing length $\ell$. A straight winding loop in the first spatial direction selects two transverse Fourier indices and produces a Gaussian boost parameter of variance $v_{\ell,M}$ at Fourier radius $M$. The determinant-one subgroup transport has trace $2\cosh X$ for Gaussian boost $X$. The two-dimensional sum and its polar limit yield linear variance growth when spatial smoothing is removed (DS-G99m).

<!-- CLAIMS: C-002 -->
From the repository root compile and run the Cargo program.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_winding_wilson_spatial_limit
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_winding_wilson_spatial_limit
~~~

<!-- CLAIMS: C-004 -->
Run the independent local Wolfram check.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_winding_wilson_spatial_limit.wl
~~~

<!-- CLAIMS: C-006 -->
Rust sums the oscillator variances over two integer indices. Wolfram uses the coefficients of a squared polynomial to count squared radial multiplicities and checks the limiting radial integral analytically. The [Rust output](results/sl2_winding_wilson_spatial_limit_rust.txt) and [Wolfram output](results/sl2_winding_wilson_spatial_limit_wolfram.txt) give finite-cutoff and limiting values. The Wilson tightness statements follow from the Gaussian distribution and the continuous limit of the normalized logarithm (DS-G99m).
