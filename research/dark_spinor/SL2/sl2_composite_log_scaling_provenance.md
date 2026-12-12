# Provenance and replay for logarithmic Gaussian composite scaling

<!-- CLAIMS: C-001 -->
Codex derived and calculated this entry on 11 December 2026 in the darkCompositeGpt workspace. The starting point is the logarithmic variance of the smeared amplitude square in the fixed-component flat Gaussian measure. The new result uses the exact characteristic function of a centered Gaussian quadratic form. It establishes limits of finite collections of smeared observables. The numerical box calculation is a check of the exact finite characteristic function and uses a finite standard deviation for normalization (DS-B98l, DS-B98m).

<!-- CLAIMS: C-002 -->
From the repository root build and run the Cargo executable.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_composite_log_scaling
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_composite_log_scaling
~~~

<!-- CLAIMS: C-004 -->
From the same directory run the independent program in the local Wolfram Kernel.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_composite_log_scaling.wl
~~~

<!-- CLAIMS: C-006 -->
Rust sums real and imaginary parts of the single-mode characteristic logarithm explicitly. Wolfram integrates the Gaussian mode through its complex logarithm. Both count the lattice modes and evaluate the specified positive amplitude covariance. Compare the [Rust replay](results/sl2_composite_log_scaling_rust.txt) and [Wolfram replay](results/sl2_composite_log_scaling_wolfram.txt) (DS-B98m).
