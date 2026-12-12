# Provenance and replay for correlated probe screening

<!-- CLAIMS: C-001 -->
Codex derived and checked this result in darkCompositeGpt on 12 December 2026. The calculation uses a fixed-mass Euclidean spinor in the correlated coframe frame and a trace-class difference of determinants. If the physical mass is $m$ and the Pauli–Villars scale is $M$, the four squared masses are $m^2+jM^2$ for $0\le j\le3$, with coefficients $(1,-3,3,-1)$. The coefficients form a third difference, giving an exact product of resolvents after a triple integral. The Ward contraction is a consequence of periodic Abelian gauge invariance of this trace (DS-G99e).

<!-- CLAIMS: C-002 -->
From the repository root compile and run the Cargo program.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_correlated_probe_screening
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_correlated_probe_screening
~~~

<!-- CLAIMS: C-004 -->
Run the independent local Wolfram calculation.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_correlated_probe_screening.wl
~~~

<!-- CLAIMS: C-006 -->
The programs check the flat unit four-torus at $m=0.7$, $M=2.5$, transfer magnitude $2\pi$, and Fourier cube radius up to $20$. Rust sums over four Fourier indices. Wolfram counts the multiplicities of the squared spatial radius using a polynomial and averages the squared transverse component by cubic symmetry. The [Rust output](results/sl2_correlated_probe_screening_rust.txt) and [Wolfram output](results/sl2_correlated_probe_screening_wolfram.txt) record the longitudinal and transverse entries and the screened scalar. The proof of trace-cutoff removal on random geometry is analytic. The subtraction scale is held fixed (DS-G99e).
