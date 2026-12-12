# Provenance and replay for the mixed three-point kernel

<!-- CLAIMS: C-001 -->
Codex derived this entry on 11 December 2026 in the local darkCompositeGpt workspace. It starts with the parity-even determinant of DS-B98d and checks a diagram beyond the one-fermion-loop contribution of DS-B98b. The two Ward identities and the cutoff argument use a single amplitude derivative and a common Pauli–Villars sum (DS-B98e).

<!-- CLAIMS: C-002 -->
From the repository root build and run the existing Cargo crate.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_mixed_pair_vector_triangle
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_mixed_pair_vector_triangle
~~~

<!-- CLAIMS: C-004 -->
Independently run the local Wolfram Kernel from the same root.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_mixed_pair_vector_triangle.wl
~~~

<!-- CLAIMS: C-006 -->
Rust applies a mapped Gauss–Legendre rule. Wolfram uses an explicit gamma-matrix representation and Clenshaw–Curtis quadrature on the simplex. Each program also evaluates the one-dimensional mass derivative and exits with failure if a check fails. Compare [the Rust transcript](results/sl2_mixed_pair_vector_triangle_rust.txt) and [the Wolfram transcript](results/sl2_mixed_pair_vector_triangle_wolfram.txt). The residuals measure numerical accuracy. The exact Ward identities follow from gauge invariance of the common regulator (DS-B98e).
