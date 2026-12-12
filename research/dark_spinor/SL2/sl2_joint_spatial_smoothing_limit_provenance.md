# Provenance and replay for joint mesh and spatial heat removal

<!-- CLAIMS: C-001 -->
Codex derived and calculated this entry in darkCompositeGpt on 11 December 2026. It uses the positive matched amplitude covariance and the same-slice two-input product with its original linearization. The new limit treats the lattice and heat cutoffs simultaneously in the Gaussian sector. Neither cutoff is held fixed while taking the other limit (DS-B98y, DS-B97c).

<!-- CLAIMS: C-002 -->
From the repository root compile and run the Cargo executable.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_joint_spatial_smoothing_limit
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_joint_spatial_smoothing_limit
~~~

<!-- CLAIMS: C-004 -->
From the same directory run the local Wolfram Kernel.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_joint_spatial_smoothing_limit.wl
~~~

<!-- CLAIMS: C-006 -->
The replays sum all retained nonzero spatial modes for the zero-transfer test. Rust groups the signed permutations of spatial triples and includes temporal signs by multiplicity. Wolfram performs the direct sum over both signs of the discrete temporal modes. Compare the [Rust replay](results/sl2_joint_spatial_smoothing_limit_rust.txt) and [Wolfram replay](results/sl2_joint_spatial_smoothing_limit_wolfram.txt) (DS-B97c).
