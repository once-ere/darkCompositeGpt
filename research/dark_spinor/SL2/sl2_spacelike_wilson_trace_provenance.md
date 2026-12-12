# Provenance and replay for elementary Wilson traces

<!-- CLAIMS: C-001 -->
Codex derived the trace law in darkCompositeGpt on 11 December 2026. The derivation starts from the finite-cell bound for the normalized spacelike geometry phase and the independent Cartan radial distribution. The four-link calculation uses only distinct links on one elementary square. It supplies a gauge-invariant consequence of the local link calculation and requires the same nonzero limiting phase normalizer (DS-B97b, DS-B97j, DS-B97k).

<!-- CLAIMS: C-002 -->
From the repository root, build and run the existing Cargo crate with this entry point.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_spacelike_wilson_trace
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_spacelike_wilson_trace
~~~

<!-- CLAIMS: C-004 -->
Use the local Wolfram Kernel from the same directory.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_spacelike_wilson_trace.wl
~~~

<!-- CLAIMS: C-006 -->
Rust integrates out one exponential analytically and integrates the other three by tensor quadrature. Wolfram independently applies Fourier inversion to the sum of the four logarithms of the exponential variables. If $L=\sum_j\log E_j$, its characteristic function at real frequency $t$ is $\mathbb E e^{itL}=\Gamma(1+it)^4$. Fourier inversion at $\log(x/16)$ then gives the survival probability of the limiting squared trace at threshold $x>0$. The two programs also integrate the finite-damping reference radial mean using different integration routines. The written derivation gives the moment and gauge-invariance identities and the scope of their use. Compare the [Rust replay](results/sl2_spacelike_wilson_trace_rust.txt) and [Wolfram replay](results/sl2_spacelike_wilson_trace_wolfram.txt) (DS-B97k).
