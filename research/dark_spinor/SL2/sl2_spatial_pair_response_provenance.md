# Provenance and replay for the spatial-heat pair response

<!-- CLAIMS: C-001 -->
Codex derived and calculated this entry on 11 December 2026 in the local darkCompositeGpt workspace. It differentiates the normalized scalar pair expectation in the smoothed quartic coupling. The numerical fixtures for the smoothed variances are from the documented lattice-refinement replay at $m=0.5$, $N=3$, $\tau=0.25$ and box side $2\pi$ (DS-B98t, DS-B98u).

<!-- CLAIMS: C-002 -->
From the repository root build and run the Cargo executable.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_spatial_pair_response
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_spatial_pair_response
~~~

<!-- CLAIMS: C-004 -->
From the same directory run the independent program in the local Wolfram Kernel.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_spatial_pair_response.wl
~~~

<!-- CLAIMS: C-006 -->
Rust checks the quartic contraction by binomial expansion and elementary normal moments. Wolfram calculates the moments symbolically for two independent normal coordinates with unequal coefficients. Both evaluate the spectral covariance and the response coefficients at multiple temporal and spatial transfers. Compare the [Rust replay](results/sl2_spatial_pair_response_rust.txt) and [Wolfram replay](results/sl2_spatial_pair_response_wolfram.txt) (DS-B98u).
