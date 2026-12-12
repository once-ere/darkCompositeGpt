# Provenance and replay for the Gaussian composite-field limit

<!-- CLAIMS: C-001 -->
Codex derived and calculated this entry in the darkCompositeGpt workspace on 11 December 2026. It uses the positive amplitude covariance of the flat leading Gaussian reference at fixed fermion component count. The probability result concerns a smeared local square under that reference. It makes no claim of nonexistence of an interacting SL2 continuum measure (DS-B99q, DS-B98l).

<!-- CLAIMS: C-002 -->
From the repository root build and run the commented Cargo executable.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_composite_gaussian_limit
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_composite_gaussian_limit
~~~

<!-- CLAIMS: C-004 -->
Independently run the local Wolfram Kernel from the repository root.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_composite_gaussian_limit.wl
~~~

<!-- CLAIMS: C-006 -->
Rust uses a hyperbolic variable for finite-cutoff radial integrals and constructs spectral quadrature by solving the Legendre recurrence. Wolfram integrates the total spectral density adaptively, evaluates the radial benchmark with a logarithmic variable, and computes exact Gaussian moments. Compare the [Rust replay](results/sl2_composite_gaussian_limit_rust.txt) and [Wolfram replay](results/sl2_composite_gaussian_limit_wolfram.txt) (DS-B98l).
