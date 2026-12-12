# Provenance and replay for the determinant-coupled neutral saddle

<!-- CLAIMS: C-001 -->
Codex derived and checked this result in darkCompositeGpt on 12 December 2026. The homogeneous pairing field is a real pseudoscalar $\Delta$ with positive cost $\Delta^2 V/(4G)$ in coframe volume $V$. For the spinor operator $K_J$ and the chirality matrix $\gamma_5$, anticommutation gives $(K_J+\Delta\gamma_5)^2=K_J^2+\Delta^2$. The determinant uses four squared masses $m^2+\Delta^2+jM^2$ with weights $(1,-3,3,-1)$ at fixed scale $M$. Differentiating the same normalized geometry and spinor weight gives the gap equation and vector response (DS-G99g).

<!-- CLAIMS: C-002 -->
From the repository root compile and run the Cargo program.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_correlated_neutral_saddle
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_correlated_neutral_saddle
~~~

<!-- CLAIMS: C-004 -->
Run the independent calculation using the local Wolfram Kernel.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_correlated_neutral_saddle.wl
~~~

<!-- CLAIMS: C-006 -->
The benchmark uses constant lapses one and two, $m=0.7$, $M=2.5$, one flavor and coupling $G=0.3$. Rust uses an exact rational combination of the four logarithms and bisects a sign change of the derivative. Wolfram retains the four separate logarithms at extended precision and solves the stationary equation independently. See the [Rust output](results/sl2_correlated_neutral_saddle_rust.txt) and [Wolfram output](results/sl2_correlated_neutral_saddle_wolfram.txt). The existence of a nonzero global minimizer above the sufficient onset bound follows analytically from negativity of the derivative at zero and growth of the effective potential (DS-G99g).
