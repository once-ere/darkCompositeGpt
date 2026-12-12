# Provenance and replay for the Wilson normalization bound

<!-- CLAIMS: C-001 -->
Codex derived the phase-independent bound in darkCompositeGpt on 11 December 2026. The proof uses a negative moment of the length of a spinor transformed by one noncompact link. Independence multiplies this moment along a distinct-link loop. Compact angular averaging bounds the probability of a bounded Wilson trace by this product. The absolute variation on the full preimage equals its reference probability divided by the magnitude of the phase normalizer. This bounds the absolute variation of the trace marginal without expanding or factorizing the phase.(DS-B97n).

<!-- CLAIMS: C-002 -->
Compile and run from the repository root.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_wilson_normalization_cost
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_wilson_normalization_cost
~~~

<!-- CLAIMS: C-004 -->
Run the independent calculation with the local Wolfram Kernel.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_wilson_normalization_cost.wl
~~~

<!-- CLAIMS: C-006 -->
Rust integrates the angular negative moment in logarithmic coordinates and then uses up to 72 Gaussian nodes in the original Cartan radial variable. Its endpoint is chosen where $\epsilon\cosh r=65$, and the omitted tail is exponentially small. Wolfram calculates the radial ratio from modified Bessel functions and verifies the angular identity symbolically. The programs reproduce the bounded-trace estimate for a four-link plaquette at trace radius three. The [Rust output](results/sl2_wilson_normalization_cost_rust.txt) and [Wolfram output](results/sl2_wilson_normalization_cost_wolfram.txt) give the one-link negative moments and resulting bounds. The normalization requirement is a consequence of domination by the positive reference in absolute variation (DS-B97n).
