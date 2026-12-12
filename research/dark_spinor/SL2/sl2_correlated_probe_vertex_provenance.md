# Provenance and replay for the correlated off-shell probe vertex

<!-- CLAIMS: C-001 -->
Codex derived and checked this result in darkCompositeGpt on 12 December 2026. The model uses a massive Euclidean probe in the chosen spin frame of the correlated geometry. The skew Dirac operator has Hermitian leading coefficients $B_\mu=\sum_a\gamma^a(E^{-1})^\mu{}_a$, where $E$ is the coframe matrix and $\gamma^a$ are Hermitian Euclidean Dirac matrices. A momentum shift adds $i\sum_\mu P_\mu B_\mu$ and the positive mass gives a uniform inverse bound. The current insertion averages the two resolvents in the same geometry before removing the external propagators. Its Ward contraction follows directly from the difference of the two inverse operators (DS-G99d).

<!-- CLAIMS: C-002 -->
From the repository root build and run the Cargo program.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_correlated_probe_vertex
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_correlated_probe_vertex
~~~

<!-- CLAIMS: C-004 -->
Independently run the local Wolfram Kernel.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_correlated_probe_vertex.wl
~~~

<!-- CLAIMS: C-006 -->
The numerical check is an equal mixture of constant lapses one and two, with mass $0.7$ and a zero connection. Rust multiplies exact resolvent numerators in a real Clifford algebra of the generators $i\gamma^a$. Wolfram uses explicit four-by-four Dirac matrices with rational momenta and checks the Ward identity before numerical evaluation. The [Rust output](results/sl2_correlated_probe_vertex_rust.txt) and [Wolfram output](results/sl2_correlated_probe_vertex_wolfram.txt) record the same transverse coefficient and the bare comparison. The general geometry and spinor cutoff result is established by the uniform inverse estimate and strong convergence on Sobolev solutions (DS-G99d).
