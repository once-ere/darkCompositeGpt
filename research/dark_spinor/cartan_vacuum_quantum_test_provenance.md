# Provenance of the Cartan vacuum and auxiliary Gaussian tests

<!-- CLAIMS: C-001 -->
The calculation starts from the dressed Lorentz-projected Cartan action, its coframe wedge term with coefficient $\beta$ and grading quadratic term with coefficient $\gamma$. The independent Lorentz-connection variation uses the Bianchi identity and the invertible-frame torsion equation. At the signed split the $f$ and $e$ metrics differ by a positive constant factor, so their torsion-free Christoffel symbols coincide; the Lorentz curvature must commute with the internal endomorphism $J$. The explicit curvature commutator at the algebraic candidate contradicts that condition (DS-G20, DS-G89, DS-G94, DS-G97).

<!-- CLAIMS: C-002 -->
At 5475b7d, Rust differentiates the diagonal density and checks its derivative against separate finite differences. Wolfram independently differentiates the polynomial, excludes the nonzero aligned case by exact elimination, and checks the rotation commutator. It computes the full auxiliary eigenvalues from the wedge polynomial plus the grading block. Rust evaluates the determinant scaling and checks the two quartic rays. The Gaussian comparison is per regulated spacetime point with a fixed coordinate measure, and the log relative to $\chi=0$ removes constants common to that comparison (DS-G97, DS-G98).

<!-- CLAIMS: C-003 -->
Run from the repository root. Add -- --curve to the Cargo command to reproduce the relative auxiliary determinant scan (DS-G98).

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    manifest="$rs/code/rust/noncompact_gauge/Cargo.toml"
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin cartan_vacuum_test
    wl=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$wl" -noprompt -script "$PWD/$rs/code/wolfram/cartan_vacuum_test.wl"
