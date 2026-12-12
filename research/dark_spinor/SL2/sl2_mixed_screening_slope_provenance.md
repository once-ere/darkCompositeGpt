# Provenance and replay for the mixed screening slope

<!-- CLAIMS: C-001 -->
Codex derived and calculated this entry in the local darkCompositeGpt workspace on 11 December 2026. It computes the derivative in squared external Euclidean momentum of the Gaussian screening diagram with one amplitude line and one transverse vector line connecting two fermion loops. The leading spectra are prescribed throughout. The normalization is fixed at zero transfer and applies only to this diagram (DS-B98f, DS-B98g).

<!-- CLAIMS: C-002 -->
From the repository root build and run the Cargo executable.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_mixed_screening_slope
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_mixed_screening_slope
~~~

<!-- CLAIMS: C-004 -->
From the same directory run the independent program in the local Wolfram Kernel.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_mixed_screening_slope.wl
~~~

<!-- CLAIMS: C-006 -->
Rust uses an elementary expression for the inner parameter integral above the fermion mass and a parameter quadrature below it. It computes the outer integral at several quadrature orders. Wolfram evaluates the parameter integral with a hyperbolic map and uses adaptive quadrature across the whole radial half-line. Compare the [Rust replay](results/sl2_mixed_screening_slope_rust.txt) and the [Wolfram replay](results/sl2_mixed_screening_slope_wolfram.txt). Their agreement is a numerical check. The estimate in the derivation establishes the cutoff limit (DS-B98g).
