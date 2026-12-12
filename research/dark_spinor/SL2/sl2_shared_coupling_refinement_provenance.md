# Provenance of the shared-coupling refinement test

<!-- CLAIMS: C-001 -->
DS-B99w was derived and replayed on 11 December 2026. It combines the conditional characteristic-function bound on the all-link phase with the exact positive-integral gap equation of the torsion singlet projection. The Gaussian coframe law makes the witness probability uniform after scaling the coframe entries. Rust solves the regulated saddle by quadrature and bisection. Wolfram uses the high-precision logarithmic form and verifies the boost-block cancellations exactly (DS-G97u, DS-G98t, DS-B99m, DS-B99w).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-shared-coupling-replay.XXXXXX)
    m=code/rust/sl2_temporal_gap_response/Cargo.toml
    cargo build --offline --locked --release --manifest-path "$m" \
      --bin sl2_shared_coupling_refinement
    cargo run --offline --locked --release --manifest-path "$m" \
      --bin sl2_shared_coupling_refinement > /tmp/sl2-shared-coupling-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_shared_coupling_refinement.wl \
      > /tmp/sl2-shared-coupling-wolfram.txt

<!-- CLAIMS: C-003 -->
Use TeX Live with PGFPlots and Markdown in a scratch directory containing the three TeX files below (DS-B99w).

<!-- CLAIMS: C-004 -->
    sed -n '/^n,kappa_phase,kappa_held_gap,/,$p' /tmp/sl2-shared-coupling-rust.txt \
      > sl2_shared_coupling_refinement_figure.csv
    pdflatex -halt-on-error sl2_shared_coupling_refinement_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_shared_coupling_refinement.tex
    pdflatex -halt-on-error -shell-escape sl2_shared_coupling_refinement_provenance.tex
