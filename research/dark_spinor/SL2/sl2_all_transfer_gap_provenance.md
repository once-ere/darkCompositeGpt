# Provenance for the two-condition SL2 all-transfer gap calculation

<!-- CLAIMS: C-001 -->
DS-B99a was developed and executed on 11 December 2026. It combines the continuous transfer shell of DS-B95 with the frequency-dependent response and angular reduction of DS-B99. Its two conditions use zero and infinite outgoing frequency. The finite-frequency gap-map residual tests the approximation between those conditions (DS-B95, DS-B99, DS-B99a).

<!-- CLAIMS: C-002 -->
Rust evaluates three quadrature resolutions, recomputes the screening at all sampled transfers for every trial, and uses a secant iteration for the zero-frequency condition. Wolfram independently integrates the asymptotic Coulomb condition at the finest Rust profile. It does not rerun the finite-frequency root search. The numerical checks, commands and figure replay are in the Cargo package and recorded results (DS-B99a).
