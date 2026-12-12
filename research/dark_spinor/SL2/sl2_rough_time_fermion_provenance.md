# Provenance and replay for the rough-time spinor determinant

<!-- CLAIMS: C-001 -->
Codex derived and checked this construction in darkCompositeGpt on 12 December 2026. The time operator for a positive rough lapse $s$ is defined by multiplication by $s^{-1/2}$ on each side of the constant-coefficient derivative $-i\gamma^0\partial_t$. With the spatial operator included, the middle operator acts on the first Sobolev space. Its elliptic graph estimate, followed by the lapse conjugation, yields the Schatten norm bounds for the six-resolvent Pauli–Villars trace (DS-G99l).

<!-- CLAIMS: C-002 -->
From the repository root compile and run the Cargo program.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_rough_time_fermion
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_rough_time_fermion
~~~

<!-- CLAIMS: C-004 -->
Run the independent local Wolfram check.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_rough_time_fermion.wl
~~~

<!-- CLAIMS: C-006 -->
The check uses a spatially constant lapse $s(t)=1+|\sin(2\pi t)|$, no connection and the zero spatial mode. Rust integrates the proper time period and sums the four-mass determinant after combining mass terms. Wolfram integrates the period symbolically and uses the hyperbolic sine determinant obtained by integrating the diagonal periodic oscillator resolvent in squared mass. Compare [Rust](results/sl2_rough_time_fermion_rust.txt) and [Wolfram](results/sl2_rough_time_fermion_wolfram.txt). The operator construction and joint cutoff estimates in the manuscript are analytic (DS-G99l).
