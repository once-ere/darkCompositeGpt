# Provenance for the fixed-coupling SL2 phase bound

<!-- CLAIMS: C-001 -->
DS-G97u was developed and executed on 11 December 2026. It uses the real-time Einstein–Cartan plaquette action of DS-G97f, the scaled rapidity law of DS-G97m and the all-link positive product normalization of DS-G97s. It conditions on a positive-density set of links with disjoint incident-face neighborhoods. The estimate at fixed bare coupling is independent of the relative rates of damping removal and four-dimensional refinement (DS-G97f, DS-G97m, DS-G97s, DS-G97u).

<!-- CLAIMS: C-002 -->
Rust enumerates the selected neighborhoods on finite periodic lattices, multiplies the exact boost blocks and integrates the aligned radial characteristic function by midpoint quadrature after removing the square-root endpoint. Wolfram checks the boost products symbolically and uses Laplace integration at zero damping and independent adaptive quadrature at positive damping. The figure compares these aligned radial factors, rather than numerically sampling the full phase. The full inequality is proved analytically by conditioning, the derivative estimate and independence (DS-G97u).
