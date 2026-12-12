# Provenance and replay for the conditioned conductance tail

<!-- CLAIMS: C-001 -->
Codex derived and calculated this entry in darkCompositeGpt on 11 December 2026. It starts from the positive spacelike-conditioned coframe reference. The matrix coefficient is the scaled coordinate-three entry of the intrinsic Dirichlet form, with no lapse multiplier. The tail arises from two independent factors in the Gaussian triangular and angular variables. The fluctuation law uses independent sites at four-dimensional refinement (DS-B97a, DS-B97f).

<!-- CLAIMS: C-002 -->
From the repository root build and run the commented Cargo calculation.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_spacelike_conductance_tail
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_spacelike_conductance_tail
~~~

<!-- CLAIMS: C-004 -->
From the same directory run the local Wolfram Kernel.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_spacelike_conductance_tail.wl
~~~

<!-- CLAIMS: C-006 -->
Rust expands the small-$\lambda$ layer by a logarithmic map. Wolfram uses geometric angular panels with a trigonometric map. Both integrate the conditional survival using the Gaussian area distribution. Compare the [Rust replay](results/sl2_spacelike_conductance_tail_rust.txt) and [Wolfram replay](results/sl2_spacelike_conductance_tail_wolfram.txt) (DS-B97f).
