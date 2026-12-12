# Provenance and replay for the vector contribution to the gap

<!-- CLAIMS: C-001 -->
Codex derived and calculated this entry in darkCompositeGpt on 11 December 2026. The constant shift in the scalar mass is inserted into the gauge-covariantly regulated vector Hessian. The vector covariance used in the outer loop is prescribed at the reference mass and is held fixed. The calculation examines both a fixed Pauli–Villars mass scale and removal proportional to the outer momentum scale (DS-B98e, DS-B98h).

<!-- CLAIMS: C-002 -->
From the repository root build and run the existing Cargo executable.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_vector_gap_force
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_vector_gap_force
~~~

<!-- CLAIMS: C-004 -->
From the same directory run Wolfram Kernel locally.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_vector_gap_force.wl
~~~

<!-- CLAIMS: C-006 -->
Rust uses the rational Pauli–Villars sum to resolve the two endpoint regions at hard momentum and integrates the scaled radial parameter analytically for the joint scaling limit. Wolfram evaluates the fixed-mass endpoint integral symbolically and the joint scaling coefficients by direct two-dimensional quadrature. Compare the [Rust replay](results/sl2_vector_gap_force_rust.txt) and the [Wolfram replay](results/sl2_vector_gap_force_wolfram.txt). The large-cutoff statements follow from the estimates in the calculation. The results constrain one part of the gap equation and leave the full coupled correction open (DS-B98h).
