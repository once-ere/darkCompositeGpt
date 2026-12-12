# Provenance and replay for the reflection-positive correlated connection

<!-- CLAIMS: C-001 -->
Codex derived and checked this model in darkCompositeGpt on 12 December 2026. Each real chart coordinate and each spatial spin-connection coefficient uses a periodic oscillator in time at each spatial Fourier mode. The covariance is $C_\omega(t)=[e^{-\omega t}+e^{-\omega(1-t)}]/[2\omega(1-e^{-\omega})]$ on the unit time circle. Its reflected kernel is expressed as a sum of two products. The interaction uses a positive spatial curvature norm and volume with a zero-shift coframe and zero temporal connection. Splitting these two time-local actions at the midpoint preserves the positivity of the reflected Gaussian form (DS-G99j).

<!-- CLAIMS: C-002 -->
From the repository root compile and run the Cargo program.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_correlated_reflection_positive
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_correlated_reflection_positive
~~~

<!-- CLAIMS: C-004 -->
Use the local Wolfram Kernel for the independent check.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_correlated_reflection_positive.wl
~~~

<!-- CLAIMS: C-006 -->
Rust checks the determinant of the reflected two-time kernel against its Gram minor. Wolfram verifies time Fourier coefficients by high-precision integration of the image covariance and computes the determinant and one-sided increment slope. Compare the [Rust output](results/sl2_correlated_reflection_positive_rust.txt) and [Wolfram output](results/sl2_correlated_reflection_positive_wolfram.txt). The proof of continuum convergence uses Gaussian supremum bounds and uniform convergence of temporal averages and spatial derivatives (DS-G99j).
