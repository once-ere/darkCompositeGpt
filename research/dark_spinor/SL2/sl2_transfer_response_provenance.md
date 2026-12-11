# Provenance for the exact angular response

<!-- CLAIMS: C-001 -->
DS-B99 was derived and executed on 11 December 2026. It takes the conserving temporally gauged quadratic response of DS-B97 and evaluates its polar-angle integrals exactly. Rust reuses the loop frequency weights across transferred momenta and tests the unreduced response and the narrow-gap benchmark. Wolfram integrates the angle symbolically and checks the one-dimensional calculation against two-dimensional adaptive quadrature. The local Cargo and Wolfram replay commands and figure instructions accompany the calculation (DS-B97, DS-B99).
