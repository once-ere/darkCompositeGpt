# Provenance of the bare-action stability calculation

<!-- CLAIMS: C-001 -->
DS-B98c was derived and replayed on 11 December 2026. It uses the known positive vector spectrum as a target Hessian and the Pauli–Villars matter response to determine the required bare inverse. The finite-cutoff stability proof uses a norm estimate for the fourth directional derivative of the finite Dirac determinant. Rust checks a two-momentum model by its spectrum, while Wolfram multiplies its explicit Dirac and momentum matrices and evaluates the determinant independently (DS-B99n, DS-B99q, DS-B98c).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-bare-stability-replay.XXXXXX)
    m=code/rust/sl2_temporal_gap_response/Cargo.toml
    cargo build --offline --locked --release --manifest-path "$m" \
      --bin sl2_spectral_bare_stability
    cargo run --offline --locked --release --manifest-path "$m" \
      --bin sl2_spectral_bare_stability > /tmp/sl2-spectral-bare-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_spectral_bare_stability.wl \
      > /tmp/sl2-spectral-bare-wolfram.txt

<!-- CLAIMS: C-003 -->
Use TeX Live with PGFPlots and Markdown in a scratch directory containing the three TeX files below (DS-B98c).

<!-- CLAIMS: C-004 -->
    sed -n '/^a,quadratic_and_fermion,/,$p' /tmp/sl2-spectral-bare-rust.txt \
      > sl2_spectral_bare_stability_figure.csv
    pdflatex -halt-on-error sl2_spectral_bare_stability_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_spectral_bare_stability.tex
    pdflatex -halt-on-error -shell-escape sl2_spectral_bare_stability_provenance.tex
