# Provenance for the conserving frequency-dependent gap response

<!-- CLAIMS: C-001 -->
Calculation DS-B97 was carried out in the SL2 revision on 11 December 2026. It uses the neutral paired block of DS-B93 and the auxiliary transverse-field calculation of DS-B94. The new inputs are a time-nonlocal gap, its temporal Wilson line and the analytic internal-energy integral. This derives the frequency-dependent response and its zero-frequency limit at fixed spatial transfer for a specified rational profile (DS-B93, DS-B94, DS-B97).

<!-- CLAIMS: C-002 -->
Rust computes the patch integral with the tangent transformation of the entire internal frequency half-line, uses two midpoint resolutions, and obtains the response by angular integration. Wolfram tests the Ward contraction with symbolic two-by-two matrices and uses independent adaptive frequency and angular quadrature. Both verify the constant-gap limit and zero static transverse response. The Cargo build instructions give the two replay commands and the numerical and figure output paths (DS-B97).
