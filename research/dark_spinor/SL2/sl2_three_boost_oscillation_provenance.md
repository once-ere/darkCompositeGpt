# Provenance of the three-boost oscillatory estimate

<!-- CLAIMS: C-001 -->
DS-G98q was derived and replayed on 11 December 2026 from the shape bounds of DS-G98l, the full coframe phase of DS-G98h, and the incident-link analysis of DS-G98p. The estimate combines two shape Jacobians, a single spatial-scale integration by parts, and a uniform quadratic sublevel bound on a six-dimensional kernel. Rust contracts the cofactor columns in the witness and evaluates the equal-ratio density. Wolfram derives the normalized boost directions and evaluates the radial limit in exact arithmetic (DS-G98h, DS-G98l, DS-G98p, DS-G98q).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-three-boost-replay.XXXXXX)
    m=code/rust/sl2_shift_constraint/Cargo.toml
    cargo run --offline --locked --release --manifest-path "$m" \
      --bin sl2_three_boost_oscillation > /tmp/sl2-three-boost-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_three_boost_oscillation.wl \
      > /tmp/sl2-three-boost-wolfram.txt

<!-- CLAIMS: C-003 -->
Use TeX Live with PGFPlots and Markdown in a scratch directory containing the three TeX files of stem sl2_three_boost_oscillation (DS-G98q).

<!-- CLAIMS: C-004 -->
    sed -n '/^rapidity_cosine,scaled_absolute_density,/,$p' /tmp/sl2-three-boost-rust.txt \
      > sl2_three_boost_oscillation_figure.csv
    pdflatex -halt-on-error sl2_three_boost_oscillation_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_three_boost_oscillation.tex
    pdflatex -halt-on-error -shell-escape sl2_three_boost_oscillation_provenance.tex
