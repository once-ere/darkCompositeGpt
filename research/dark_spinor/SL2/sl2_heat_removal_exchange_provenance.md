# Provenance and replay for zero-heat exchange feedback

<!-- CLAIMS: C-001 -->
Codex derived and calculated this entry in darkCompositeGpt on 11 December 2026. It uses a common amplitude and phase insertion obtained by local heat-time counterterms. The fermion inverse and vertex use matched zero-momentum Taylor subtractions. In screening only the specified mixed two-triangle diagram is varied, with the original triangle and vector line held fixed (DS-B98f, DS-B97d, DS-B97e).

<!-- CLAIMS: C-002 -->
From the repository root build and run the Cargo calculation.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_heat_removal_exchange
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_heat_removal_exchange
~~~

<!-- CLAIMS: C-004 -->
From the same directory run the local Wolfram Kernel.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_heat_removal_exchange.wl
~~~

<!-- CLAIMS: C-006 -->
Rust uses a cancellation-resistant form of the Taylor differences. The last radial panel uses a scaled reciprocal map, and two radial and parameter orders verify the screening value. Wolfram independently computes the original differences and the original triangle numerator on the ball of radius two. Compare the [Rust replay](results/sl2_heat_removal_exchange_rust.txt) and [Wolfram replay](results/sl2_heat_removal_exchange_wolfram.txt) (DS-B97e).
