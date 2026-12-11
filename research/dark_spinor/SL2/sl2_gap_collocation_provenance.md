# Provenance for the multifrequency SL2 gap calculation

<!-- CLAIMS: C-001 -->
DS-B99b was developed and executed on 11 December 2026. It extends the two outgoing-frequency test DS-B99a by replacing a single rational gap shape with a logarithmically interpolated profile. The angle-integrated conserving response of DS-B99 is recomputed with each new profile. The numerical result is a collocation approximation with held-out residual checks (DS-B99, DS-B99a, DS-B99b).

<!-- CLAIMS: C-002 -->
Rust implements the relaxed iteration, stable divided differences and the full transfer integrals. Wolfram independently rebuilds the saved interpolant and checks its asymptotic equation by Gauss–Legendre quadrature. The source, saved outputs and terminal instructions are part of the SL2 Cargo and Wolfram replay package (DS-B99b).
