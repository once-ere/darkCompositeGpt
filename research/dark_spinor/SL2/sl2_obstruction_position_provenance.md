# Provenance and replay for obstruction recalculation II

<!-- CLAIMS: C-001 -->
Codex recalculated the obstruction on 11 December 2026 in the local darkCompositeGpt workspace using the Laplace transform of the positive amplitude measure. This calculation starts with a heat-kernel integral in position space. It derives the ultraviolet coefficient from the short-distance square of that kernel, using Gaussian characteristic functions to check the consequence for the law (DS-B99q, DS-B98q).

<!-- CLAIMS: C-002 -->
From the repository root build and run the Cargo program.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_obstruction_position
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_obstruction_position
~~~

<!-- CLAIMS: C-004 -->
Independently run the local Wolfram Kernel.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_obstruction_position.wl
~~~

<!-- CLAIMS: C-006 -->
Rust integrates two heat times in logarithmic coordinates. Wolfram verifies the four-dimensional Gaussian spatial integral symbolically and uses reciprocal heat times for its numerical calculation. Compare the [Rust replay](results/sl2_obstruction_position_rust.txt) and [Wolfram replay](results/sl2_obstruction_position_wolfram.txt) (DS-B98q).
