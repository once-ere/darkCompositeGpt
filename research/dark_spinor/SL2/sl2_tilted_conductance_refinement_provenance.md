# Provenance and replay for tilted spacelike conductance refinement

<!-- CLAIMS: C-001 -->
Codex derived and calculated this entry in darkCompositeGpt on 11 December 2026. It uses the spacelike-conditioned coframe reference, the all-link geometry phase, and the positively scaled Dirichlet coefficient in the third coordinate. The new limit is joint for these particular curvature, volume and conductance probes under the normalized oscillatory phase. It follows from truncation and independent blocks rather than a mean of the full random elliptic operator (DS-B97b, DS-B97f, DS-B97g).

<!-- CLAIMS: C-002 -->
From the repository root compile and run the Cargo calculation.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_tilted_conductance_refinement
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_tilted_conductance_refinement
~~~

<!-- CLAIMS: C-004 -->
From the same directory run the local Wolfram Kernel.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_tilted_conductance_refinement.wl
~~~

<!-- CLAIMS: C-006 -->
Both replays evaluate the finite volume-conductance cross moment and the Gaussian characteristic combination at stated probes. The lattice limit itself is derived by the block argument. Compare the [Rust replay](results/sl2_tilted_conductance_refinement_rust.txt) and [Wolfram replay](results/sl2_tilted_conductance_refinement_wolfram.txt) (DS-B97g).
