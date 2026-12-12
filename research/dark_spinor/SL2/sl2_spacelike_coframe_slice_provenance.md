# Provenance and replay for the spacelike coframe slice

<!-- CLAIMS: C-001 -->
Codex derived and calculated this entry in darkCompositeGpt on 11 December 2026. It uses the project upper-triangular time-column gauge with Lorentz-frame rows and coordinate columns. The positive metric tested is the full Lorentz pullback to the coordinate slice after changing sign, with the time-row shift included. Conditioning on that metric being positive defines an explicit alternative one-site reference and does not assert a coupled continuum measure (DS-G98t, DS-B98z, DS-B97a).

<!-- CLAIMS: C-002 -->
From the repository root compile and run the Cargo program.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_spacelike_coframe_slice
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_spacelike_coframe_slice
~~~

<!-- CLAIMS: C-004 -->
From the same directory run the local Wolfram Kernel.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_spacelike_coframe_slice.wl
~~~

<!-- CLAIMS: C-006 -->
Rust resolves the angular endpoint by the variable $\sqrt{1-2q}$ and checks the probability against its elementary value. Wolfram independently uses the beta distribution and computes the reciprocal chi moment. Compare the [Rust replay](results/sl2_spacelike_coframe_slice_rust.txt) and [Wolfram replay](results/sl2_spacelike_coframe_slice_wolfram.txt) (DS-B97a).
