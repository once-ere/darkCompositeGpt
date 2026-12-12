# Provenance and replay for spatial heat pair refinement

<!-- CLAIMS: C-001 -->
Codex derived and calculated this entry on 11 December 2026 in darkCompositeGpt. The pair interaction is changed from spacetime smoothing to spatial-only smoothing at each time slice. This choice is used both for the four-dimensional lattice refinement bound and for temporal reflection positivity of the scalar pair measure. The constant spatial fluctuation sector is fixed out and the mean pair is input (DS-B98o, DS-B98t).

<!-- CLAIMS: C-002 -->
From the repository root build and run the Cargo executable.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_spatial_heat_pair_refinement
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_spatial_heat_pair_refinement
~~~

<!-- CLAIMS: C-004 -->
From the same directory run the local Wolfram Kernel.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_spatial_heat_pair_refinement.wl
~~~

<!-- CLAIMS: C-006 -->
Both programs sum spectral covariances for the spatially smoothed fluctuations and independently compare the reflected Green kernel with a finite temporal Fourier sum. Rust enumerates all signed spatial lattice modes. Wolfram groups them by absolute triples. The continuum numerical benchmark truncates the exponentially convergent spatial sum. Compare the [Rust replay](results/sl2_spatial_heat_pair_refinement_rust.txt) and [Wolfram replay](results/sl2_spatial_heat_pair_refinement_wolfram.txt) (DS-B98t).
