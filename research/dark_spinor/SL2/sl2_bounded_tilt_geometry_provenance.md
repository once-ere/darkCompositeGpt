# Provenance and replay for the bounded matter geometry test

<!-- CLAIMS: C-001 -->
Codex derived and calculated this entry in darkCompositeGpt on 11 December 2026. It uses the time-gauge damped coframe and Cartan link laws of the normalized product reference. The new quantities are the compact-cylinder rates and the necessary normalizer scaling after insertion of a bounded matter weight. The result applies to total-variation tightness of finitely many tracked raw coordinates. A conditional matter probability is normalized before inserting a bounded positive factor (DS-G98t, DS-B98t, DS-B98x).

<!-- CLAIMS: C-002 -->
From the repository root build and run the commented Cargo program.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_bounded_tilt_geometry
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_bounded_tilt_geometry
~~~

<!-- CLAIMS: C-004 -->
Independently run the local Wolfram Kernel.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_bounded_tilt_geometry.wl
~~~

<!-- CLAIMS: C-006 -->
Rust computes the chi-square lower tail via a stable positive integral and integrates the link normalizer in a square-root coordinate. Wolfram uses an incomplete gamma function for the coframe and direct adaptive radial integration for the link. Compare the [Rust replay](results/sl2_bounded_tilt_geometry_rust.txt) and [Wolfram replay](results/sl2_bounded_tilt_geometry_wolfram.txt) (DS-B98x).
