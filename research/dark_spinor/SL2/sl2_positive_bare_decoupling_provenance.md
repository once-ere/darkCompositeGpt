# Provenance of the positive bare continuum trajectory

<!-- CLAIMS: C-001 -->
DS-B99y was derived and replayed on 11 December 2026. It uses the independent axial matching and the common Gaussian determinant responses at fixed positive gap. The limiting exchange statements follow from uniform covariance bounds and the already subtracted loop integrals. Rust evaluates finite-cutoff inverse and off-shell traces. Wolfram independently integrates the canonical inverses at representative cutoffs and evaluates the asymptotic unit-massless exchange in the original radial coordinate (DS-B99n, DS-B99t, DS-B99v, DS-B99x, DS-B99y).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-positive-bare-replay.XXXXXX)
    m=code/rust/sl2_temporal_gap_response/Cargo.toml
    cargo build --offline --locked --release --manifest-path "$m" \
      --bin sl2_positive_bare_decoupling
    cargo run --offline --locked --release --manifest-path "$m" \
      --bin sl2_positive_bare_decoupling > /tmp/sl2-positive-bare-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_positive_bare_decoupling.wl \
      > /tmp/sl2-positive-bare-wolfram.txt

<!-- CLAIMS: C-003 -->
Use TeX Live with Markdown and PGFPlots in a scratch directory containing the three TeX files below (DS-B99y).

<!-- CLAIMS: C-004 -->
    sed -n '/^log10_Lambda,sigma_canonical_inverse,/,$p' /tmp/sl2-positive-bare-rust.txt \
      > sl2_positive_bare_decoupling_figure.csv
    pdflatex -halt-on-error sl2_positive_bare_decoupling_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_positive_bare_decoupling.tex
    pdflatex -halt-on-error -shell-escape sl2_positive_bare_decoupling_provenance.tex
