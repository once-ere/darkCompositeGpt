# Provenance for the completed spatial-gap loop comparison

<!-- CLAIMS: C-001 -->
DS-B99e was developed and executed on 11 December 2026. It numerically integrates the cutoff-free matched polarization difference of DS-B99c, combining both derivatives of the chosen straight Wilson segment with the prescribed Gaussian gap deformation. The kinetic-only insertion is a diagnostic comparison with the same deformed propagators (DS-B99c, DS-B99e).

<!-- CLAIMS: C-002 -->
Rust uses reduced real formulas for the Pauli traces, exact azimuthal elimination and mapped Gaussian quadrature at four resolutions. Wolfram independently checks the unrestricted complex matrix integrand at the recorded point and the azimuthal mean. The straight-path Ward proof applies to the full continuum integral. The numeric residuals measure the quadrature at the four reported transfer pairs (DS-B99e).
