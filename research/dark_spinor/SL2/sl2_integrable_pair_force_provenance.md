# Provenance and replay for the finite pair contribution to the gap

<!-- CLAIMS: C-001 -->
Codex derived and calculated this entry in the darkCompositeGpt workspace on 11 December 2026. It extends the flat invariant action by two finite-regulator operators that begin at cubic degree about the chosen reference. The matching conditions prescribe the mass derivatives of the two inverse pair responses while keeping their leading values fixed. The numerical scale used to damp the phase derivative at large transfer is $M=m=0.5$. The matched vector Hessian and its gap force continue to use the stated common Pauli–Villars prescription (DS-B98h, DS-B98j, DS-B98k).

<!-- CLAIMS: C-002 -->
From the repository root compile and run the commented Cargo executable.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_integrable_pair_force
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_integrable_pair_force
~~~

<!-- CLAIMS: C-004 -->
From the same directory run the local Wolfram Kernel.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_integrable_pair_force.wl
~~~

<!-- CLAIMS: C-006 -->
Rust checks the three-site quadratic identity and integrates the phase force first in radius and first in squared spectral mass as independent comparisons. Wolfram differentiates the invariant on the same three-site geometry and evaluates the radial force using adaptive integration. Compare the [Rust replay](results/sl2_integrable_pair_force_rust.txt) and [Wolfram replay](results/sl2_integrable_pair_force_wolfram.txt) (DS-B98k).
