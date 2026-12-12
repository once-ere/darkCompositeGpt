# Provenance of the spectral separation

<!-- CLAIMS: C-001 -->
DS-B99q was derived and replayed on 11 December 2026 using the matched inverses in DS-B99o and the amplitude logarithm identity from DS-B99p. The derivation checks complex zeros, the logarithmic cut, the residues and the large contour. Rust uses Gauss quadrature on a compactified logarithmic mass coordinate. Wolfram integrates directly in the logarithmic mass, and checks the two cut formulas at a timelike transfer using adaptive quadrature split at their Feynman-parameter roots (DS-B99o, DS-B99p, DS-B99q).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-torsion-spectral-replay.XXXXXX)
    m=code/rust/sl2_temporal_gap_response/Cargo.toml
    cargo run --offline --locked --release --manifest-path "$m" \
      --bin sl2_torsion_spectral_response > /tmp/sl2-torsion-spectral-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_torsion_spectral_response.wl \
      > /tmp/sl2-torsion-spectral-wolfram.txt

<!-- CLAIMS: C-003 -->
Use TeX Live with PGFPlots and Markdown in a scratch directory containing the three TeX files of stem sl2_torsion_spectral_response (DS-B99q).

<!-- CLAIMS: C-004 -->
    sed -n '/^s,amplitude,/,$p' /tmp/sl2-torsion-spectral-rust.txt \
      > sl2_torsion_spectral_response_figure.csv
    pdflatex -halt-on-error sl2_torsion_spectral_response_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_torsion_spectral_response.tex
    pdflatex -halt-on-error -shell-escape sl2_torsion_spectral_response_provenance.tex
