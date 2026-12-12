# Provenance and replay for the pure correlated phase

<!-- CLAIMS: C-001 -->
Codex derived and checked this entry in darkCompositeGpt on 12 December 2026. The continuum reference has independent real Fourier amplitudes of variance $(1+4\pi^2|k|^2)^{-8}$ at $k\in\mathbb Z^4$. The normalized weight is the real phase $\exp[i\alpha\mathcal R-i\xi V]$, with $\mathcal R$ the Einstein–Cartan scalar integral and $V$ the volume. The proof of cutoff removal uses almost-sure convergence of the fields, grid curvature, and fixed Wilson traces, and domination of the phase by one. The positive-action term $\mathcal I$ enters only to bound $|\mathcal R|$ (DS-G99c).

<!-- CLAIMS: C-002 -->
From the repository root build and run the Cargo program.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_correlated_pure_phase
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_correlated_pure_phase
~~~

<!-- CLAIMS: C-004 -->
Run the independent check using the local Wolfram Kernel.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_correlated_pure_phase.wl
~~~

<!-- CLAIMS: C-006 -->
Rust directly sums the four-dimensional Fourier cube at two sizes and adds analytic tails using the counts of max-norm shells. Wolfram counts modes at each squared radius as coefficients of $(1+2\sum_{j=1}^8 x^{j^2})^4$. It also calculates the commutator variance coefficient by summing squared norms of commutators of the six real Pauli generators. Applying the Gaussian fourth moment and coframe inverse-minor bound gives the recorded upper estimates for the normalizer control. The [Rust output](results/sl2_correlated_pure_phase_rust.txt) and [Wolfram output](results/sl2_correlated_pure_phase_wolfram.txt) record both numerical checks (DS-G99c).
