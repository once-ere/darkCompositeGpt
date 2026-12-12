# Provenance of the joint screened projection

<!-- CLAIMS: C-001 -->
DS-B99g was derived and executed on 11 December 2026. The charge-one parabolic band and matched contact come from DS-B99f. DS-B99e supplies the straight-segment polarization difference, now evaluated at the fitted amplitude. The earlier fixed-amplitude replay continues to use its original four probe transfers. The two-field covariance and separable kernel in this note are explicitly specified model choices (DS-B99e, DS-B99f, DS-B99g).

<!-- CLAIMS: C-002 -->
Rust computes the closed iteration, finite polarization difference, numerical Ward contraction, and quadrature refinements. Wolfram independently inverts the two-field matrix and integrates the parabolic shell at the archived amplitude. The matrix inversion check at the six transfers ingests the Rust polarization coefficients. It checks the screening and vertex calculation given those coefficients. The replay instructions give the Cargo build, the local Wolfram application command, and the figure and PDF build (DS-B99g).

<!-- CLAIMS: C-003 -->
The same-day replay correction replaces one global frequency map in the pairing shell with finite panels and a mapped infinite tail. The independent Wolfram replay uses a composite Simpson rule in a hyperbolic frequency coordinate. The earlier numbers and tolerance are preserved in commit 01f65b9. The response and screening formulas are identical across the two replays (DS-B99g, DS-B99h).
