# Provenance and replay for removing the Pauli–Villars scale

<!-- CLAIMS: C-001 -->
Codex derived and checked these leading spectral asymptotics in darkCompositeGpt on 12 December 2026. The determinant is a finite difference of four logarithms at squared masses $m^2+x+jM^2$, with coefficients $(1,-3,3,-1)$ and overall factor one half. Here $m>0$ is a probe mass, $x$ the squared homogeneous pairing field, and $M$ the subtraction scale. The analysis uses the leading count of eigenvalues of the squared self-adjoint four-component Euclidean Dirac operator with inverse coframe in its principal symbol. Rescaling the count gives the volume and first gap coefficients. Separating the light term gives the logarithmic second gap derivative (DS-G99h).

<!-- CLAIMS: C-002 -->
From the repository root compile and run the Cargo program.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_correlated_pv_asymptotics
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_correlated_pv_asymptotics
~~~

<!-- CLAIMS: C-004 -->
Run the independent calculation with the local Wolfram Kernel.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_correlated_pv_asymptotics.wl
~~~

<!-- CLAIMS: C-006 -->
Rust evaluates the closed flat radial mass combinations and the limiting constants. Wolfram integrates the combined logarithmic difference and the rational derivative differences directly in $y=|p|^2/M^2$ at extended precision. Both use $m^2+x=0.49$ for finite-scale examples. The [Rust output](results/sl2_correlated_pv_asymptotics_rust.txt) and [Wolfram output](results/sl2_correlated_pv_asymptotics_wolfram.txt) record the results. The comparison of principal forms and the spectral limit extend the leading coefficients to the stated smooth coframe samples (DS-G99h).
