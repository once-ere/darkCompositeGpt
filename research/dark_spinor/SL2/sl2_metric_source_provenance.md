# Provenance for the quadratic coframe source subtraction

<!-- CLAIMS: C-001 -->
DS-G98b was derived and executed on 11 December 2026. It starts from the free Gaussian coframe-amplitude test of DS-G97z. The new calculation removes the divergent quadratic term in the characteristic logarithm and proves convergence for each fixed smooth source. It also tests whether the subtracted functional could be the characteristic functional of a finite complex measure on real fields (DS-G97z, DS-G98b).

<!-- CLAIMS: C-002 -->
Rust reuses Fourier radius multiplicities and evaluates the characteristic logarithm with a series near small eigenvalues to avoid cancellation. Wolfram enumerates modes directly and evaluates the logarithm with higher precision. These checks probe constant sources. Convergence for nonconstant sources and the finite-measure obstruction follow from the analytic estimates (DS-G98b).
