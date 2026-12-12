# Provenance of the transfer-only Pauli screening test

<!-- CLAIMS: C-001 -->
DS-B99u was derived and replayed on 11 December 2026. It combines the on-shell Pauli spectral exchange with the linear interference trace for a specified transfer-only off-shell extension. The proof uses the regulated radial integral and the complete derivative sign pattern of the Pauli form factor. Rust and Wolfram compute both cutoff slopes and the spectral derivative at zero (DS-B87, DS-B99r, DS-B99u).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-pauli-screening-replay.XXXXXX)
    m=code/rust/sl2_temporal_gap_response/Cargo.toml
    cargo build --offline --locked --release --manifest-path "$m" \
      --bin sl2_pauli_screening_counterterm
    cargo run --offline --locked --release --manifest-path "$m" \
      --bin sl2_pauli_screening_counterterm > /tmp/sl2-pauli-screening-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_pauli_screening_counterterm.wl \
      > /tmp/sl2-pauli-screening-wolfram.txt

<!-- CLAIMS: C-003 -->
Use TeX Live with PGFPlots and Markdown from a scratch directory containing the three TeX files listed below (DS-B99u).

<!-- CLAIMS: C-004 -->
    sed -n '/^s,limit,sharp_slope,/,$p' /tmp/sl2-pauli-screening-rust.txt \
      > sl2_pauli_screening_counterterm_figure.csv
    pdflatex -halt-on-error sl2_pauli_screening_counterterm_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_pauli_screening_counterterm.tex
    pdflatex -halt-on-error -shell-escape sl2_pauli_screening_counterterm_provenance.tex
