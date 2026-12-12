# Provenance and replay for obstruction recalculation III

<!-- CLAIMS: C-001 -->
Codex recalculated this result on 11 December 2026 in the local darkCompositeGpt workspace from the two-element product of the positive amplitude propagators. A Feynman parameter gives the fixed-mass difference. The length of its allowed interval at a specified squared mass gives the positive spectral density. This entry tests the unsubtracted Gaussian composite covariance and the transfer dependence of its finite difference (DS-B99q, DS-B98r).

<!-- CLAIMS: C-002 -->
From the repository root compile and run the Cargo program.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_obstruction_spectral
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_obstruction_spectral
~~~

<!-- CLAIMS: C-004 -->
Run the local Wolfram Kernel from the same directory.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_obstruction_spectral.wl
~~~

<!-- CLAIMS: C-006 -->
Rust integrates in logarithmic masses to resolve the positive spectral triangle. Wolfram integrates directly in the two masses. Both compare direct and dispersive integrations at the two fixed masses. See the [Rust replay](results/sl2_obstruction_spectral_rust.txt) and [Wolfram replay](results/sl2_obstruction_spectral_wolfram.txt) (DS-B98r).
