# Provenance and replay for the spatial composite in the pair law

<!-- CLAIMS: C-001 -->
Codex derived and calculated this entry on 11 December 2026 in the darkCompositeGpt workspace. It combines the two-input heat product with spatial-only smoothing and uses the bounded interacting pair density to pass Gaussian composite estimates through lattice refinement. The calculated continuum object is a smeared composite of the flat pair fields with the spatial zero sector fixed out (DS-B98n, DS-B98t, DS-B98y).

<!-- CLAIMS: C-002 -->
From the repository root build and run the Cargo program.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_spatial_composite_gibbs
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_spatial_composite_gibbs
~~~

<!-- CLAIMS: C-004 -->
From the same directory run the local Wolfram Kernel.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_spatial_composite_gibbs.wl
~~~

<!-- CLAIMS: C-006 -->
Both programs independently enumerate the pairs of squared spatial input norms for the fixed outgoing momentum and evaluate the temporal covariance sum. Wolfram also checks the constant-input multiplier algebraically. Compare the [Rust replay](results/sl2_spatial_composite_gibbs_rust.txt) and [Wolfram replay](results/sl2_spatial_composite_gibbs_wolfram.txt) (DS-B98y).
