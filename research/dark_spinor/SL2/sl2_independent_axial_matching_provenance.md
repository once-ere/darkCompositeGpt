# Provenance of independent axial matching

<!-- CLAIMS: C-001 -->
DS-B99x was derived and replayed on 11 December 2026. It supplies a local axial-current counterterm to the Einstein–Cartan convention with its independent curvature coefficient, then matches the induced singlet coefficient to the fixed-gap equation. Rust varies the 24 independent contorsion coordinates and evaluates two currents and a refinement sequence. Wolfram checks the stationary polynomial in general current components and evaluates the same matching independently (DS-G97e, DS-G98t, DS-B99m, DS-B99w, DS-B99x).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-independent-axial-replay.XXXXXX)
    m=code/rust/sl2_einstein_cartan/Cargo.toml
    cargo build --offline --locked --release --manifest-path "$m" \
      --bin sl2_independent_axial_matching
    cargo run --offline --locked --release --manifest-path "$m" \
      --bin sl2_independent_axial_matching > /tmp/sl2-independent-axial-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_independent_axial_matching.wl \
      > /tmp/sl2-independent-axial-wolfram.txt

<!-- CLAIMS: C-003 -->
Use TeX Live with PGFPlots and Markdown from a scratch directory containing the three TeX files below (DS-B99x).

<!-- CLAIMS: C-004 -->
    sed -n '/^n,kappa_curvature,kappa_axial,/,$p' /tmp/sl2-independent-axial-rust.txt \
      > sl2_independent_axial_matching_figure.csv
    pdflatex -halt-on-error sl2_independent_axial_matching_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_independent_axial_matching.tex
    pdflatex -halt-on-error -shell-escape sl2_independent_axial_matching_provenance.tex
