# Provenance of the flat boost Jacobian

<!-- CLAIMS: C-001 -->
DS-G98i was derived and executed on 11 December 2026. The input is the common time-link boost with identity space links on a periodic lattice. Rust builds the rescaled derivative in site-major order, checks its limiting rank modulo 101 and computes the logarithm of the normal Jacobian by Cholesky factorization. Wolfram verifies the adjoint signs by Lorentz-matrix conjugation and assembles the exact limiting derivative in component-major order using periodic differences (DS-G98i).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-boost-replay.XXXXXX)
    m=code/rust/sl2_shift_constraint/Cargo.toml
    cargo run --locked --offline --release --manifest-path "$m" \
      --bin sl2_flat_boost_jacobian > /tmp/sl2-boost-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_flat_boost_jacobian.wl \
      > /tmp/sl2-boost-wolfram.txt

<!-- CLAIMS: C-003 -->
The output gives the limiting ranks and rescaled Jacobian. From a temporary directory containing the three LaTeX sources of stem sl2_flat_boost_jacobian, use TeX Live with PGFPlots and Markdown to build (DS-G98i).

<!-- CLAIMS: C-004 -->
    sed -n '/^rapidity,/,$p' /tmp/sl2-boost-rust.txt \
      > sl2_flat_boost_jacobian_figure.csv
    pdflatex -halt-on-error sl2_flat_boost_jacobian_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_flat_boost_jacobian.tex
    pdflatex -halt-on-error -shell-escape sl2_flat_boost_jacobian_provenance.tex
