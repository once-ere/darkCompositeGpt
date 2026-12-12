# Provenance of the spectral fermion calculation

<!-- CLAIMS: C-001 -->
DS-B99s was derived and replayed on 11 December 2026 from the transverse spectrum of DS-B99q and the Ward conventions of DS-B86. It combines the first gauge exchange with momentum subtraction at zero. Rust uses fixed Gaussian rules at two orders. Wolfram uses adaptive integration and checks the mass average and Ward contraction independently (DS-B86, DS-B99q, DS-B99s).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-spectral-fermion-replay.XXXXXX)
    m=code/rust/sl2_temporal_gap_response/Cargo.toml
    cargo run --offline --locked --release --manifest-path "$m" \
      --bin sl2_spectral_fermion_response > /tmp/sl2-spectral-fermion-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_spectral_fermion_response.wl \
      > /tmp/sl2-spectral-fermion-wolfram.txt

<!-- CLAIMS: C-003 -->
Use TeX Live with PGFPlots and Markdown in a scratch directory containing the three TeX files of stem sl2_spectral_fermion_response (DS-B99s).

<!-- CLAIMS: C-004 -->
    sed -n '/^s,normalized_vector,/,$p' /tmp/sl2-spectral-fermion-rust.txt \
      > sl2_spectral_fermion_response_figure.csv
    pdflatex -halt-on-error sl2_spectral_fermion_response_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_spectral_fermion_response.tex
    pdflatex -halt-on-error -shell-escape sl2_spectral_fermion_response_provenance.tex
