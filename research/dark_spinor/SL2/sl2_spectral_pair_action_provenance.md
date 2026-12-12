# Provenance of invariant pair matching

<!-- CLAIMS: C-001 -->
DS-B98d was derived and replayed on 11 December 2026. It builds the amplitude and phase Hessians from two invariants, preserving the reference circle and the matched gap. The proof of finite-mode stabilization uses invariants vanishing through degree five about that circle. Rust checks rotation and the directional Hessian by polynomial evaluation. Wolfram verifies the Hessian and symmetry independently and uses the direct pole-subtracted inverse to obtain the prescribed values (DS-B99q, DS-B98c, DS-B98d).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-spectral-pair-action-replay.XXXXXX)
    m=code/rust/sl2_temporal_gap_response/Cargo.toml
    cargo build --offline --locked --release --manifest-path "$m" \
      --bin sl2_spectral_pair_action
    cargo run --offline --locked --release --manifest-path "$m" \
      --bin sl2_spectral_pair_action > /tmp/sl2-spectral-pair-action-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_spectral_pair_action.wl \
      > /tmp/sl2-spectral-pair-action-wolfram.txt

<!-- CLAIMS: C-003 -->
Use TeX Live with PGFPlots and Markdown in a scratch directory containing the three TeX files below (DS-B98d).

<!-- CLAIMS: C-004 -->
    sed -n '/^s,amplitude_target,phase_target,/,$p' /tmp/sl2-spectral-pair-action-rust.txt \
      > sl2_spectral_pair_action_figure.csv
    pdflatex -halt-on-error sl2_spectral_pair_action_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_spectral_pair_action.tex
    pdflatex -halt-on-error -shell-escape sl2_spectral_pair_action_provenance.tex
