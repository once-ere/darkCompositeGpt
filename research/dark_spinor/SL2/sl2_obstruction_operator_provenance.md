# Provenance and replay for obstruction recalculation IV

<!-- CLAIMS: C-001 -->
Codex recalculated the obstruction in the darkCompositeGpt workspace on 11 December 2026. This check uses only the positive spectral mass in a finite window to compare the localized covariance to the Dirichlet resolvent of a spatially bounded four-dimensional cube. The spectrum of the Dirichlet operator certifies nonsummability even without the sharp logarithmic coefficient (DS-B99q, DS-B98s).

<!-- CLAIMS: C-002 -->
From the repository root build and run the Cargo program.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_obstruction_operator
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_obstruction_operator
~~~

<!-- CLAIMS: C-004 -->
Independently run the local Wolfram Kernel.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_obstruction_operator.wl
~~~

<!-- CLAIMS: C-006 -->
Rust computes the cutoff Rayleigh quotient by absolute-coordinate multiplicities. Wolfram obtains the one-dimensional Fourier coefficients by exact integration and their tensor-product multiplicities by generating polynomials. Both sum the Dirichlet lower contributions and check the finite torus witness. Compare the [Rust replay](results/sl2_obstruction_operator_rust.txt) and [Wolfram replay](results/sl2_obstruction_operator_wolfram.txt) (DS-B98s).
