# Provenance and replay for the spatial quartic screening derivative

<!-- CLAIMS: C-001 -->
Codex derived and calculated this result on 11 December 2026 in darkCompositeGpt. It uses the first amplitude covariance derivative of the spatially filtered quartic in the mixed two-triangle diagram. The temporal momentum integration for the Gaussian site variances is carried out analytically before computing the spatial integral. It uses the infinite-volume coefficient at fixed spatial heat time and a fixed vector covariance (DS-B98f, DS-B98u, DS-B98w).

<!-- CLAIMS: C-002 -->
From the repository root build and run the Cargo program.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_spatial_mixed_screening
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_spatial_mixed_screening
~~~

<!-- CLAIMS: C-004 -->
From the same directory run the local Wolfram Kernel.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_spatial_mixed_screening.wl
~~~

<!-- CLAIMS: C-006 -->
Rust uses the shared cancellation-resistant triangle evaluator and integrates the full radial half-line with three quadrature orders. Wolfram evaluates the triangle with its original numerator and independently checks the finite ball $k<2$. The shared triangle routine was extracted with the earlier mixed-screening replay reproduced. Compare the [Rust replay](results/sl2_spatial_mixed_screening_rust.txt) and [Wolfram replay](results/sl2_spatial_mixed_screening_wolfram.txt) (DS-B98f, DS-B98w).
