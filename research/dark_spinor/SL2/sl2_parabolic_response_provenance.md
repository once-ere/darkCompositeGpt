# Provenance for the parabolic paired-band reference

<!-- CLAIMS: C-001 -->
DS-B99f was derived and executed on 11 December 2026. It evaluates the absolute polarization of a constant-gap parabolic band with the vacuum-matched contact. This complements DS-B99e, which evaluates the difference relative to that same gap and band for a momentum-dependent deformation (DS-B99e, DS-B99f).

<!-- CLAIMS: C-002 -->
Rust uses the spectral frequency integral, analytic azimuthal averaging, and mapped Gaussian quadrature of the remaining radial and polar variables. Wolfram integrates the same band directly using a separate radial map and checks the contact by adaptive quadrature. The numerical Ward defects are checks on a contracted identity. They are not bounds for the total quadrature error in individual components. Both calculations and the figure have terminal replay instructions (DS-B99f).
