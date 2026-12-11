# Provenance of the constrained Cartan quantum calculation

<!-- CLAIMS: C-001 -->
The auxiliary Hessian is derived from the local Cartan wedge action and grading quadratic form. The quadratic canonical treatment uses the second-class delta functions and determinant rather than an unconstrained Gaussian configuration-space integral. The calculation assumes the local branch and a nonsingular Hessian. The real Euclidean quartic obstruction concerns a different integration prescription and is not removed by this local result (DS-G90, DS-G98, DS-G99g). [Senjanović, second-class phase-space measure](https://hrcak.srce.hr/file/489576#page=10).

<!-- CLAIMS: C-002 -->
At GitHub main commit 864a5b7, Rust assembles the full 40-by-40 bracket matrix and factors both determinants. Wolfram independently builds the exact integer matrix and checks its rank, the square-root determinant, and the symbolic null-source residue. Numerically the Rust source example has residue $20.5$ in units of its positive Newton coefficient. The two independent transverse traceless components follow from the symbolic quadratic expression after imposing source conservation (DS-G99g, DS-G99h).

<!-- CLAIMS: C-003 -->
Run from the repository root. Add -- --curve to the Cargo command for the relative determinant and constraint Jacobian scan (DS-G99g).

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    manifest="$rs/code/rust/noncompact_gauge/Cargo.toml"
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin cartan_dirac_measure
    wl=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$wl" -noprompt -script "$PWD/$rs/code/wolfram/cartan_dirac_measure.wl"
