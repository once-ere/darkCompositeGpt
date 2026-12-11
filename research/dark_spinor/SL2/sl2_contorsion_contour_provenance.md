# Provenance for the SL2 contorsion contour with fluctuating coframes

<!-- CLAIMS: C-001 -->
DS-G97v was developed and executed on 11 December 2026. It uses the contorsion Hessian and the Einstein–Cartan axial coefficient of DS-G97g. Its new measure choice is normalization separately at each coframe before averaging over the coframe probability. The continuum construction couples all refinements to the same coordinate white noise through the rotated Gaussian contour (DS-G97g, DS-G97v).

<!-- CLAIMS: C-002 -->
Rust calculates the contour covariance eigenvalues, the axial polynomial by monomial integration and the refinement table by midpoint summation. Wolfram calculates the complex contour factors and polynomial exactly and uses adaptive integration for the coframe entry. The build instructions give both replay commands and figure reproduction. This contour acts on algebraic contorsion, with the coframe reference law specified as an input (DS-G97v).
