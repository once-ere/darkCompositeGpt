# Provenance of axial stiffness equivalence

<!-- CLAIMS: C-001 -->
DS-G98w was derived and replayed on 11 December 2026. The proof separates the Lorentz axial projection of contorsion and completes its square with either a local current counterterm or a change of its stiffness. Rust uses a mixed contorsion tensor and two external current signs. Wolfram computes the full polynomial transformation, determinant, Jacobian and Gaussian precision in the 24 independent entries (DS-G97e, DS-G97g, DS-B99x, DS-G98v, DS-G98w).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-axial-stiffness-replay.XXXXXX)
    m=code/rust/sl2_contorsion_contour/Cargo.toml
    cargo build --offline --locked --release --manifest-path "$m" \
      --bin sl2_axial_stiffness_equivalence
    cargo run --offline --locked --release --manifest-path "$m" \
      --bin sl2_axial_stiffness_equivalence > /tmp/sl2-axial-stiffness-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_axial_stiffness_equivalence.wl \
      > /tmp/sl2-axial-stiffness-wolfram.txt

<!-- CLAIMS: C-003 -->
Use TeX Live with PGFPlots and Markdown from a scratch directory containing the three TeX files below (DS-G98w).

<!-- CLAIMS: C-004 -->
    sed -n '/^n,direct_loss,stiffness_loss/,$p' /tmp/sl2-axial-stiffness-rust.txt \
      > sl2_axial_stiffness_equivalence_figure.csv
    pdflatex -halt-on-error sl2_axial_stiffness_equivalence_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_axial_stiffness_equivalence.tex
    pdflatex -halt-on-error -shell-escape sl2_axial_stiffness_equivalence_provenance.tex
