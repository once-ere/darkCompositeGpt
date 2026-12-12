# Provenance and replay for local links in the normalized phase

<!-- CLAIMS: C-001 -->
Codex derived and calculated this entry in darkCompositeGpt on 11 December 2026. The calculation uses the integrated spacelike geometry phase and bounds the effect of removing finitely many local supports. The link analysis uses its Cartan radial distribution and compact rotations. It identifies the matrix limit after scalar rescaling and leaves other collective definitions of a connection open (DS-B97b, DS-B97g, DS-B97j).

<!-- CLAIMS: C-002 -->
From the repository root compile and run the Cargo program.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_local_link_phase_limit
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_local_link_phase_limit
~~~

<!-- CLAIMS: C-004 -->
From the same directory run the local Wolfram Kernel.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_local_link_phase_limit.wl
~~~

<!-- CLAIMS: C-006 -->
Rust evaluates the two singular-value moments with a square-root endpoint map and checks the determinant product identity. Wolfram integrates the native radial moments and computes the Lorentz rank with explicit compact matrices and Pauli matrices. Compare the [Rust replay](results/sl2_local_link_phase_limit_rust.txt) and [Wolfram replay](results/sl2_local_link_phase_limit_wolfram.txt) (DS-B97j).
