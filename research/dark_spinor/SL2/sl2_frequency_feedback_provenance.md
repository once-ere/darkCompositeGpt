# Provenance for the SL2.2 separable frequency feedback calculation

<!-- CLAIMS: C-001 -->
DS-B98 was calculated and executed on 11 December 2026. It combines the representative transfer and auxiliary Gaussian transverse sector of DS-B94 with the frequency-dependent conserving response of DS-B97. The new pairing input is a separable frequency kernel with the rational basis $P(\nu)=\nu^2/[(0.006)^2+\nu^2]$ for Euclidean frequency $\nu$. The positive gap solution and the covariance values are predictions of that model (DS-B94, DS-B97, DS-B98).

<!-- CLAIMS: C-002 -->
The Rust program reduces the symmetric energy shell integral analytically and computes both gap coefficient residuals with midpoint quadrature on tangent coordinates. It solves with Newton iteration in the logarithm of the low-frequency gap and the ratio of the two coefficients, recomputing the conserving response on every evaluation. The independent Wolfram program uses adaptive quadrature and its two-variable root solver. The build instructions provide commands to reproduce the calculations and figure (DS-B98).
