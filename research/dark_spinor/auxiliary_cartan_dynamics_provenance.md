# Provenance of the auxiliary Cartan dynamics calculation

<!-- CLAIMS: C-001 -->
The calculation adds a tetrad-wedge quadratic form for the second Lorentz-vector one-form $f^a$ and an algebraic Hodge quadratic form for the grading one-form $b$. It uses a full dressed connection with an invertible coframe $e^a$ in vacuum and projects only the Lorentz part of its curvature in the action. The choice is a classical effective description of the extra fields. The Dirac-block Cartan conventions, dressing covariance, and recovery of Einstein–Cartan are recorded by DS-G19, DS-G20, DS-G21 and DS-G27. [Wise, Cartan gravity, Sections 3 and 5](https://arxiv.org/pdf/gr-qc/0611154).

<!-- CLAIMS: C-002 -->
The source and machine outputs are at 9a776cb. Wolfram checks the mixed brackets in the four-dimensional fundamental representation. Rust contracts both alternating tensors and exactly verifies the inverse of the 16-component Hessian on every matrix unit. Wolfram separately expands the wedge polynomial, differentiates it, and computes the ranks and eigenvalues. The isotropic scan normalizes the common $C/\ell^4$ factor to one and uses $\beta=\kappa=1$ (DS-G89, DS-G90, DS-G91).

<!-- CLAIMS: C-003 -->
Run from the repository root. The CSV generated below supplies the figure's horizontal coordinate $\chi$ and the three eigenvalues of the $f$ Hessian grouped by multiplicity (DS-G91).

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    manifest="$rs/code/rust/noncompact_gauge/Cargo.toml"
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin auxiliary_cartan
    wl=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$wl" -noprompt -script "$PWD/$rs/code/wolfram/auxiliary_cartan.wl"
    out=$(mktemp -d)
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin auxiliary_cartan -- --curve > "$out/auxiliary_cartan_curve.csv"
    figure="$PWD/$rs/figures/auxiliary_cartan_curve.tex"
    (cd "$out" && pdflatex -interaction=nonstopmode -halt-on-error "$figure")
