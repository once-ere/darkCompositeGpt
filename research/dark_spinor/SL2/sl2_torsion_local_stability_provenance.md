# Provenance of the local stabilization test

<!-- CLAIMS: C-001 -->
DS-B99p was derived and replayed on 11 December 2026. It takes the three matched inverses from DS-B99o and derives the least coefficients of their $s^2$ shifts for pointwise nonnegativity. The separate reflection test uses two positive times and the sign of the second time derivative at zero. The Rust quadrature computes the maxima by bisection. Wolfram uses numerical maximization. The benchmark frequency integrals use the analytic scalar logarithm and different integration coordinates (DS-B99o, DS-B99p).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-torsion-local-replay.XXXXXX)
    m=code/rust/sl2_temporal_gap_response/Cargo.toml
    cargo run --offline --locked --release --manifest-path "$m" \
      --bin sl2_torsion_local_stability > /tmp/sl2-torsion-local-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_torsion_local_stability.wl \
      > /tmp/sl2-torsion-local-wolfram.txt

<!-- CLAIMS: C-003 -->
Use TeX Live with PGFPlots and Markdown in a scratch directory containing the three TeX files of stem sl2_torsion_local_stability (DS-B99p).

<!-- CLAIMS: C-004 -->
    sed -n '/^s,amplitude,/,$p' /tmp/sl2-torsion-local-rust.txt \
      > sl2_torsion_local_stability_figure.csv
    pdflatex -halt-on-error sl2_torsion_local_stability_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_torsion_local_stability.tex
    pdflatex -halt-on-error -shell-escape sl2_torsion_local_stability_provenance.tex
