# Provenance and replay for flat interacting pair refinement

<!-- CLAIMS: C-001 -->
Codex derived and calculated this entry on 11 December 2026 in the local darkCompositeGpt workspace. It specifies a positive quartic perturbation of the matched pair Gaussian on a periodic four-dimensional mesh. The physical box and heat time stay fixed and the mean pair field is held at the prescribed radius. The results establish a cutoff limit of this particular interacting pair law (DS-B98n, DS-B98o).

<!-- CLAIMS: C-002 -->
From the repository root build and run the Cargo executable.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_flat_pair_gibbs_refinement
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_flat_pair_gibbs_refinement
~~~

<!-- CLAIMS: C-004 -->
Independently run the local Wolfram Kernel from the repository root.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_flat_pair_gibbs_refinement.wl
~~~

<!-- CLAIMS: C-006 -->
The lattice programs group tuples of equal absolute coordinates and account for signs and permutations. The continuum replay truncates the remaining exponentially convergent mode sum. The lattice sums include all retained modes and the normalization column is a lower bound obtained from the computed Gaussian action expectation. Compare the [Rust replay](results/sl2_flat_pair_gibbs_refinement_rust.txt) and [Wolfram replay](results/sl2_flat_pair_gibbs_refinement_wolfram.txt) (DS-B98o).
