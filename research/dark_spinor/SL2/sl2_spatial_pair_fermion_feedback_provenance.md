# Provenance and replay for quartic pair feedback into the fermion and vertex

<!-- CLAIMS: C-001 -->
Codex derived and calculated this entry in darkCompositeGpt on 11 December 2026. The pair covariance derivative comes from the spatially smoothed quartic law. This entry inserts it into one pair exchange at fixed mass, and varies the internal Dirac line with the same unit vector-current convention. The calculation uses periodic boson modes and compares antiperiodic temporal external fermion modes (DS-B98t, DS-B98u, DS-B98v).

<!-- CLAIMS: C-002 -->
From the repository root build and run the commented Cargo executable.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_spatial_pair_fermion_feedback
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_spatial_pair_fermion_feedback
~~~

<!-- CLAIMS: C-004 -->
Independently run the local Wolfram Kernel from the repository root.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_spatial_pair_fermion_feedback.wl
~~~

<!-- CLAIMS: C-006 -->
Rust checks an oblique Ward contraction in real Clifford algebra and evaluates the projected sums. Wolfram verifies the contraction with explicit Dirac matrices and independently groups spatial lattice shells for the symmetric benchmark. Compare the [Rust replay](results/sl2_spatial_pair_fermion_feedback_rust.txt) and [Wolfram replay](results/sl2_spatial_pair_fermion_feedback_wolfram.txt) (DS-B98v).
