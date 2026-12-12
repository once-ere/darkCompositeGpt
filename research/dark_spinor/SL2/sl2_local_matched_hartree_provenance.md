# Provenance and replay for the local-matched pair Hartree closure

<!-- CLAIMS: C-001 -->
Codex derived and calculated this entry in darkCompositeGpt on 11 December 2026. It defines a restricted Gaussian Hartree approximation with the same constant and spatial kinetic matching used in the first pair response. The proof solves its two variance consistency equations and removes the heat cutoff using a contraction bound uniform in heat time at each admissible coupling. The microscopic fermion background and matched spectrum are input (DS-B97d, DS-B97i).

<!-- CLAIMS: C-002 -->
From the repository root build and run the Cargo executable.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_local_matched_hartree
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_local_matched_hartree
~~~

<!-- CLAIMS: C-004 -->
From the same directory run the local Wolfram Kernel.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_local_matched_hartree.wl
~~~

<!-- CLAIMS: C-006 -->
Rust iterates the two-dimensional rescaled momentum integral at finite and zero heat times and checks a quadrature refinement. Wolfram integrates the total spectral masses and iterates the analytically time-reduced limiting map. Compare the [Rust replay](results/sl2_local_matched_hartree_rust.txt) and [Wolfram replay](results/sl2_local_matched_hartree_wolfram.txt) (DS-B97i).
