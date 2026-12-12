# Provenance of the combined spectral self-energy

<!-- CLAIMS: C-001 -->
DS-B99z was derived and replayed on 11 December 2026. It fixes the signs of amplitude and phase exchange by varying the same Euclidean inverse used for vector exchange, then subtracts the first two Taylor coefficients. Rust uses the positive cut weights and the massless atoms in a common quadrature module. Wolfram checks the two pair contributions by adaptive integration and evaluates the spectral masses independently (DS-B99q, DS-B99s, DS-B99z).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-pair-self-energy-replay.XXXXXX)
    m=code/rust/sl2_temporal_gap_response/Cargo.toml
    cargo build --offline --locked --release --manifest-path "$m" \
      --bin sl2_spectral_pair_self_energy
    cargo run --offline --locked --release --manifest-path "$m" \
      --bin sl2_spectral_pair_self_energy > /tmp/sl2-spectral-pair-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_spectral_pair_self_energy.wl \
      > /tmp/sl2-spectral-pair-wolfram.txt

<!-- CLAIMS: C-003 -->
Use TeX Live with PGFPlots and Markdown in a scratch directory containing the three TeX files below (DS-B99z).

<!-- CLAIMS: C-004 -->
    sed -n '/^s,amplitude_mass,phase_mass,/,$p' /tmp/sl2-spectral-pair-rust.txt \
      > sl2_spectral_pair_self_energy_figure.csv
    pdflatex -halt-on-error sl2_spectral_pair_self_energy_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_spectral_pair_self_energy.tex
    pdflatex -halt-on-error -shell-escape sl2_spectral_pair_self_energy_provenance.tex
