# Provenance for the all-link SL2 refinement

<!-- CLAIMS: C-001 -->
The calculation was carried out on 11 December 2026 in the SL2 revision of Dark Composite GPT. It extends the site-wise conformal calculation in DS-G97q and uses the Einstein–Cartan link convention in DS-G97f, the scaled radial law in DS-G97m, and the bi-rotation-invariant covariance in DS-G97r. The new result is the shared-edge projection and its use in taking the refinement limit (DS-G97s).

<!-- CLAIMS: C-002 -->
The Rust program calculates complementary minors, integrates coframe polynomials by a two-node quadrature in each of thirteen independent coordinates, and integrates the radial moments by refined midpoint sums with the square-root endpoint removed. Wolfram computes the coframe integrals by polynomial moments exactly and independently gets the radial moments from modified Bessel functions. Both recover the identity-coframe normalization, and Wolfram gives the phase variance as an exact rational (DS-G97s).

<!-- CLAIMS: C-003 -->
The build and execution commands, tool paths, numerical controls, text output paths, and figure replay are in the accompanying Cargo crate's BUILD_INSTRUCTIONS.md. The plotted ordinates are phase variances. The limiting phase integral comes from the Gaussian convergence proof (DS-G97s).
