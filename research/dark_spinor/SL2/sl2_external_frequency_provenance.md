# Provenance for the external-frequency gap test

<!-- CLAIMS: C-001 -->
Calculation DS-B96 was developed and executed on 11 December 2026 in the SL2 revision. It tests the archived DS-B95 pairing projection by leaving the outgoing Euclidean frequency free while keeping the scalar trial gap $0.1\exp(-28.638)$ and all exchange parameters fixed. Both signs of the internal frequency are integrated. The continuum comparison ratio at large outgoing frequency is the full right-hand side of the projected gap equation divided by this trial gap (DS-B95, DS-B96).

<!-- CLAIMS: C-002 -->
Rust uses midpoint quadrature in the transformed coordinates and checks two refinements for the one-dimensional limiting integral. Wolfram uses Gaussian quadrature for the finite-frequency calculation and adaptive arbitrary-precision integration for the limiting integral. Both calculate its analytic lower bound and check that it exceeds one. The records in results retain the numeric output, and the Cargo build instructions specify the replay commands and inputs (DS-B96).
