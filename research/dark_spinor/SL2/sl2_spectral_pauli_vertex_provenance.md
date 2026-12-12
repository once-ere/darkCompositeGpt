# Provenance of the spectral Pauli calculation

<!-- CLAIMS: C-001 -->
DS-B99r was derived and replayed on 11 December 2026. It combines the on-shell projection from DS-B99l with the transverse spectral measure from DS-B99q. Rust uses fixed Gaussian quadrature in the coframe-independent loop parameters and a compactified logarithmic mass. Wolfram uses adaptive integration with the square root of the logarithmic mass. The independently integrated continuum contribution is archived beside the massless term (DS-B99l, DS-B99q, DS-B99r).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-spectral-pauli-replay.XXXXXX)
    m=code/rust/sl2_temporal_gap_response/Cargo.toml
    cargo run --offline --locked --release --manifest-path "$m" \
      --bin sl2_spectral_pauli_vertex > /tmp/sl2-spectral-pauli-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_spectral_pauli_vertex.wl \
      > /tmp/sl2-spectral-pauli-wolfram.txt

<!-- CLAIMS: C-003 -->
Use TeX Live with PGFPlots and Markdown in a scratch directory containing the three TeX files of stem sl2_spectral_pauli_vertex (DS-B99r).

<!-- CLAIMS: C-004 -->
    sed -n '/^s,massless,/,$p' /tmp/sl2-spectral-pauli-rust.txt \
      > sl2_spectral_pauli_vertex_figure.csv
    pdflatex -halt-on-error sl2_spectral_pauli_vertex_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_spectral_pauli_vertex.tex
    pdflatex -halt-on-error -shell-escape sl2_spectral_pauli_vertex_provenance.tex
