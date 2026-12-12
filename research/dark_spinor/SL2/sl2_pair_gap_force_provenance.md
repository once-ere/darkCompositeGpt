# Provenance and replay for the Gaussian gap force

<!-- CLAIMS: C-001 -->
Codex derived and calculated this entry on 11 December 2026 in the local darkCompositeGpt workspace. It differentiates the amplitude, phase and vector Hessians of the specific rotation-invariant flat action about a uniform scalar mass. The prescribed inverse Hessians are held fixed as matching targets at that reference. The Gaussian gap equation includes all three fluctuation blocks of this reference. The part of the cutoff dependence calculated here is specific to the nonlinear invariant extension used for matching (DS-B98d, DS-B98h, DS-B98i).

<!-- CLAIMS: C-002 -->
From the repository root compile and run the Cargo executable.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_pair_gap_force
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_pair_gap_force
~~~

<!-- CLAIMS: C-004 -->
Independently run the local Wolfram Kernel.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_pair_gap_force.wl
~~~

<!-- CLAIMS: C-006 -->
Rust compares numerical derivatives of the full matched pair Hessians with the compact derivative formulas. Wolfram checks the cancellation symbolically and evaluates the parameter denominators with adaptive quadrature. Both compute the total spectral weights and the leading power coefficient. Rust additionally samples the cutoff integral for $\Lambda=L$. Compare the [Rust replay](results/sl2_pair_gap_force_rust.txt) and [Wolfram replay](results/sl2_pair_gap_force_wolfram.txt) (DS-B98i).
