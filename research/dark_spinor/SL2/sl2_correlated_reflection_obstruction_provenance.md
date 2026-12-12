# Provenance and replay for the correlated reflection obstruction

<!-- CLAIMS: C-001 -->
Codex derived and checked this criterion in darkCompositeGpt on 12 December 2026. The observable is the spatial average of the logarithm of the positive coframe volume density. A bounded clipped forward difference between times $h$ and $2h$ and its time reflection converge to opposite clipped derivatives. Dominated convergence makes the limiting reflected product strictly negative whenever the derivative is nonzero with positive probability. The determinant and pairing weights at finite positive mass and Pauli–Villars scale preserve that event because their density with respect to the reference is strictly positive (DS-G99i).

<!-- CLAIMS: C-002 -->
From the repository root build and run the Cargo program.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_correlated_reflection_obstruction
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_correlated_reflection_obstruction
~~~

<!-- CLAIMS: C-004 -->
Use the local Wolfram Kernel for the independent check.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_correlated_reflection_obstruction.wl
~~~

<!-- CLAIMS: C-006 -->
Rust uses the stable cosine second-difference identity and compares two temporal cutoffs. Wolfram evaluates separate Fourier covariance sums at the three reflected time differences. Their [Rust output](results/sl2_correlated_reflection_obstruction_rust.txt) and [Wolfram output](results/sl2_correlated_reflection_obstruction_wolfram.txt) concern the unbounded Gaussian benchmark. The analytic argument with a bounded observable extends the sign obstruction to the interacting measures (DS-G99i).
