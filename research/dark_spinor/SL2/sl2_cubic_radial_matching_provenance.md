# Provenance and replay for the radial cubic correction

<!-- CLAIMS: C-001 -->
Codex derived and calculated this entry in the darkCompositeGpt workspace on 11 December 2026. The added operator is invariant under rotation of the two real pair fields. It changes the derivative of the amplitude Hessian along the homogeneous field at fixed bare matching kernels. The calculated power law holds for the flat Gaussian force with the leading covariances prescribed and with the determinant cutoff removed in fixed positive proportion to the outer cutoff, or faster (DS-B98i, DS-B98j).

<!-- CLAIMS: C-002 -->
From the repository root compile and run the Cargo check.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_cubic_radial_matching
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_cubic_radial_matching
~~~

<!-- CLAIMS: C-004 -->
Independently run the local Wolfram Kernel from the repository root.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_cubic_radial_matching.wl
~~~

<!-- CLAIMS: C-006 -->
Rust extracts the Hessian from polynomial coefficients and applies a centered difference in the reference amplitude. Wolfram differentiates the same invariant exactly and checks an orthogonal rotation. The programs independently evaluate the total spectral masses with different integration algorithms. Compare the [Rust replay](results/sl2_cubic_radial_matching_rust.txt) and [Wolfram replay](results/sl2_cubic_radial_matching_wolfram.txt) (DS-B98j).
