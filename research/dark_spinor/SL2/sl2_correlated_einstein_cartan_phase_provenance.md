# Provenance and replay for the correlated Einstein–Cartan phase

<!-- CLAIMS: C-001 -->
Codex derived and checked this result in darkCompositeGpt on 12 December 2026. The construction uses correlated spin transports from a twice continuously differentiable connection, a positive curvature norm and a positive volume coefficient. It inserts the Einstein–Cartan scalar and the cosmological volume as a real phase. The spin generator sends a Hermitian matrix $X$ to $fX+Xf^\dagger$ for a traceless complex two-by-two matrix $f$. The scalar convention sums $L(F_{ab})^a{}_c\eta^{cb}$ over $a,b,c$, where $F_{ab}$ is the curvature in the coframe and $\eta=\operatorname{diag}(1,-1,-1,-1)$. The bound $|\mathcal R|\le4\sqrt3\sqrt{V\mathcal I}$ relates the integrated scalar $\mathcal R$, volume $V$, and positive curvature action $\mathcal I$ (DS-G99b).

<!-- CLAIMS: C-002 -->
From the repository root compile and run the Cargo program.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_correlated_einstein_cartan_phase
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_correlated_einstein_cartan_phase
~~~

<!-- CLAIMS: C-004 -->
Run the independent calculation with the local Wolfram Kernel.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_correlated_einstein_cartan_phase.wl
~~~

<!-- CLAIMS: C-006 -->
Rust checks the six raised Lorentz entries in terms of Pauli coefficients. Wolfram builds the full action in the Hermitian matrix basis by matrix multiplication and trace. Both calculate the illustrative scalar and phase for the identity coframe and a constant connection. See the [Rust output](results/sl2_correlated_einstein_cartan_phase_rust.txt) and [Wolfram output](results/sl2_correlated_einstein_cartan_phase_wolfram.txt). The cutoff and normalization statements follow analytically from uniform convergence of plaquette curvatures and dominated convergence (DS-G99b).
