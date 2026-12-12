# Provenance and replay for the mixed screening integral

<!-- CLAIMS: C-001 -->
Codex derived and calculated this entry on 11 December 2026 in darkCompositeGpt. In a flat Euclidean reference, an amplitude propagator and a transverse-vector propagator connect two fermion triangles, each with one real scalar mass insertion and two vector insertions. The projection selects the part of the two-point inverse response orthogonal to the external momentum. The calculation holds the positive leading covariances fixed during removal of the two loop regulators. It evaluates the finite correction before any additional finite normalization of the vector slope (DS-B98e, DS-B98f).

<!-- CLAIMS: C-002 -->
From the repository root build and run the existing Cargo crate.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_mixed_spectral_screening
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_mixed_spectral_screening
~~~

<!-- CLAIMS: C-004 -->
Rust first compares the directly shifted triangle and the version that subtracts its identically vanishing value at zero external transfer. It evaluates the full radial integral, using a reciprocal map on the last interval, and repeats the calculation at three quadrature orders (DS-B98f).

<!-- CLAIMS: C-005 -->
From the same repository root run the independent replay.

<!-- CLAIMS: C-006 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_mixed_spectral_screening.wl
~~~

<!-- CLAIMS: C-007 -->
Wolfram evaluates the original triangle numerator in the ball with inner momentum length less than two. It independently generates quadrature nodes and weights by diagonalizing the symmetric tridiagonal matrix for the normalized Legendre polynomial recurrence. Compare the results in [the Rust transcript](results/sl2_mixed_spectral_screening_rust.txt) and [the Wolfram transcript](results/sl2_mixed_spectral_screening_wolfram.txt). The full numerical values are from Rust. The analytical bound covers the part of the integral outside the independent benchmark ball (DS-B98f).
