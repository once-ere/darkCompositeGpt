# Provenance for the momentum–frequency gap calculation

<!-- CLAIMS: C-001 -->
DS-B99d was developed and executed on 11 December 2026. It extends the projected SL2.2 gap to variable outgoing energy within the shell while retaining Fermi-surface patch screening. It reuses the exact angle response of DS-B99 and the logarithmic frequency-profile interpolation of DS-B99b. The angular primitive, radial interpolation and fitted versus held-out residuals are new (DS-B99, DS-B99b, DS-B99d).

<!-- CLAIMS: C-002 -->
The Rust program solves the projected equation on three quadrature grids and prints the fitted profile, nodal residual maximum and held-out residuals. Wolfram independently evaluates the outgoing-frequency asymptote by reconstructing the stored profile and using Gaussian quadrature in two variables. It does not independently rerun the nonlinear solve. The Cargo build instructions specify the two runs and the figure replay (DS-B99d).
