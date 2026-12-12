# Provenance and replay for temporal Einstein–Cartan curvature on oscillator paths

<!-- CLAIMS: C-001 -->
Codex derived and checked this construction in darkCompositeGpt on 12 December 2026. Time is a unit circle and each spatial Fourier coefficient of a boost field has covariance $[(2\pi n)^2+\omega^2]^{-1}$ at temporal mode $n$. A derivative paired against a square-integrable test has variance bounded by the squared norm of that test. In the zero-shift coframe and temporal gauge the curvature coefficient is a cofactor of the spatial coframe, independent of the reference gauge field. Conditioning on that coframe defines the temporally rough action. Time reflection takes a positive-half derivative pairing to minus the negative-half pairing (DS-G99k).

<!-- CLAIMS: C-002 -->
From the repository root compile and run the Cargo program.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_correlated_temporal_curvature
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_correlated_temporal_curvature
~~~

<!-- CLAIMS: C-004 -->
Use the local Wolfram Kernel for the independent check.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_correlated_temporal_curvature.wl
~~~

<!-- CLAIMS: C-006 -->
Rust compares the variance of the half-circle increment with a finite odd-mode sum plus a tail bound, then evaluates a cosine pairing using its two nonzero Fourier coefficients. Wolfram computes the half-circle variance from the image covariance and integrates the cosine Fourier coefficients explicitly. Their [Rust output](results/sl2_correlated_temporal_curvature_rust.txt) and [Wolfram output](results/sl2_correlated_temporal_curvature_wolfram.txt) record the conditional Gaussian variances and an illustrative phase normalizer. The reflection positivity of the interacting weight comes from the half-circle factorization and does not require a numerical test of the full measure (DS-G99k).
