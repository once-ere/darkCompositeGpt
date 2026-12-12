# Provenance of the one-loop Pauli form factor

<!-- CLAIMS: C-001 -->
DS-B99l was derived and executed on 11 December 2026. It uses a fixed flat Minkowski Dirac reference, on-shell massive external fermions, and a Feynman-gauge photon with mass introduced as an infrared regulator. The charge-stripped Pauli term is identified using the Gordon identity. Rust integrates the two Feynman parameters and checks the exact zero-photon-mass result. Wolfram verifies the projected gamma numerator at rational Breit-frame kinematics and evaluates finite-mass and zero-photon-mass quadratures independently (DS-B99l).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-pauli-replay.XXXXXX)
    m=code/rust/sl2_temporal_gap_response/Cargo.toml
    cargo run --locked --offline --release --manifest-path "$m" \
      --bin sl2_dirac_pauli_form > /tmp/sl2-pauli-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_dirac_pauli_form.wl \
      > /tmp/sl2-pauli-wolfram.txt

<!-- CLAIMS: C-003 -->
All form-factor numbers are normalized by $g^2/(8\pi^2)$. The figure varies $s=-q^2$ with fermion mass one. In a scratch directory containing the three LaTeX sources of stem sl2_dirac_pauli_form, use TeX Live with PGFPlots and Markdown (DS-B99l).

<!-- CLAIMS: C-004 -->
    sed -n '/^transfer_squared,/,$p' /tmp/sl2-pauli-rust.txt \
      > sl2_dirac_pauli_form_figure.csv
    pdflatex -halt-on-error sl2_dirac_pauli_form_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_dirac_pauli_form.tex
    pdflatex -halt-on-error -shell-escape sl2_dirac_pauli_form_provenance.tex
