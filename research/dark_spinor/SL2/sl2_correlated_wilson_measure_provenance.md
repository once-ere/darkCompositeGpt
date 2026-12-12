# Provenance and replay for the correlated SL2 Wilson measure

<!-- CLAIMS: C-001 -->
Codex derived and checked this continuum construction in darkCompositeGpt on 12 December 2026. The key choice is to sample a common twice continuously differentiable Lie-algebra-valued connection and form every edge transport from it. This changes the independent link reference that produces escaping Wilson traces. The Gaussian coefficient variance is $(1+4\pi^2|k|^2)^{-8}$ on the unit four-torus. At positive curvature coupling the normalized joint law multiplies the Gaussian reference by the exponential of minus a positive curvature action and an optional volume penalty (DS-G99a).

<!-- CLAIMS: C-002 -->
From the repository root build and run the commented Cargo program.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_correlated_wilson_measure
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_correlated_wilson_measure
~~~

<!-- CLAIMS: C-004 -->
Independently run the local Wolfram Kernel.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_correlated_wilson_measure.wl
~~~

<!-- CLAIMS: C-006 -->
The square check uses two constant connection matrices $b\sigma_1$ and $c\sigma_3$, where $b=0.8$, $c=1.1$ and the Pauli matrices are $\sigma_1=\left(\begin{smallmatrix}0&1\\1&0\end{smallmatrix}\right)$ and $\sigma_3=\operatorname{diag}(1,-1)$. Rust multiplies their explicit determinant-one transport matrices and verifies the trace formula. Wolfram calculates their symbolic matrix exponentials and checks the chart condition and curvature commutator independently. At lapse $s$ and zero shift the commutator has squared matrix norm $8b^2c^2$ and contributes curvature energy $8sb^2c^2$. The two outputs are [Rust](results/sl2_correlated_wilson_measure_rust.txt) and [Wolfram](results/sl2_correlated_wilson_measure_wolfram.txt). The convergence of measures is an analytic argument using absolute convergence of the Fourier series and dominated convergence of normalized weights. The square check uses exact transports for constant matrices, so it requires no numerical evolution solver (DS-G99a).
