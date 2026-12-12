# Provenance and replay for obstruction recalculation I

<!-- CLAIMS: C-001 -->
Codex recalculated this result on 11 December 2026 in the darkCompositeGpt workspace directly from the positive amplitude spectral measure and the Gaussian contraction. This entry uses the sharp cutoff on both Fourier momenta and establishes a statement about local composite fields at fixed component count. The covariance input is the project's positive amplitude measure (DS-B99q, DS-B98p).

<!-- CLAIMS: C-002 -->
From the repository root build and run the Cargo program.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_obstruction_momentum
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_obstruction_momentum
~~~

<!-- CLAIMS: C-004 -->
From the same directory run the local Wolfram Kernel.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_obstruction_momentum.wl
~~~

<!-- CLAIMS: C-006 -->
Both replays check the finite-cutoff transfer densities, the integrated Gaussian test variance and the single-coordinate fourth-moment ratio. Rust uses a hyperbolic radial coordinate. Wolfram uses linear radial panels and obtains Legendre quadrature weights by a symmetric recurrence matrix. Compare the [Rust replay](results/sl2_obstruction_momentum_rust.txt) and [Wolfram replay](results/sl2_obstruction_momentum_wolfram.txt) (DS-B98p).
