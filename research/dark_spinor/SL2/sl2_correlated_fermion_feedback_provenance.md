# Provenance and replay for the determinant-coupled SL2 response

<!-- CLAIMS: C-001 -->
Codex derived and checked this result in darkCompositeGpt on 12 December 2026. The finite-difference fermion trace has squared masses $m^2+jM^2$ and coefficients $(1,-3,3,-1)$. At real periodic source it is nonpositive, so its exponent for $n_f$ fermion flavors is a bounded positive multiplier on the correlated geometry law. Derivatives of that jointly normalized law give the covariance of the determinant source derivatives in the polarization and the covariance of the propagator with the determinant derivative in the off-shell vertex (DS-G99f).

<!-- CLAIMS: C-002 -->
From the repository root compile and run the Cargo program.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_correlated_fermion_feedback
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_correlated_fermion_feedback
~~~

<!-- CLAIMS: C-004 -->
Independently run the local Wolfram Kernel.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_correlated_fermion_feedback.wl
~~~

<!-- CLAIMS: C-006 -->
Rust combines the four determinant terms before summation and checks the normalized propagator derivative by a centered numerical difference. Wolfram sums the individual logarithms and differentiation formulas by spatial radial multiplicities at extended precision. The benchmark uses two constant lapses with equal prior weights, mass $0.7$, subtraction scale $2.5$, and temporal source $0.8$. The [Rust output](results/sl2_correlated_fermion_feedback_rust.txt) and [Wolfram output](results/sl2_correlated_fermion_feedback_wolfram.txt) show the posterior weight, polarization, and the propagator derivative. The proof uses the source derivative bounds of the trace-class determinant, rather than the benchmark, to pass to the continuum (DS-G99f).
