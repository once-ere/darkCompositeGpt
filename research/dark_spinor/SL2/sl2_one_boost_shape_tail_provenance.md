# Provenance of the one-boost shape-tail calculation

<!-- CLAIMS: C-001 -->
DS-G98m was derived and executed on 11 December 2026. It combines the coframe-shift shape integral with the boost-plus-rotation decomposition of one timelike plaquette. The proof uses the cancellation of the growing radial phase on the shift constraint and the limiting shape Jacobian. Rust checks a nonzero bounded contraction and evaluates the frozen-angle rapidity integral. Wolfram multiplies the Lorentz matrices and integrates the same tail in the scaled radial cosine. The divergence for fluctuating angles uses a smooth test on a neighborhood of the stated angular example (DS-G98h, DS-G98l, DS-G98m).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-one-boost-replay.XXXXXX)
    m=code/rust/sl2_shift_constraint/Cargo.toml
    cargo run --offline --locked --release --manifest-path "$m" \
      --bin sl2_one_boost_shape_tail > /tmp/sl2-one-boost-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_one_boost_shape_tail.wl \
      > /tmp/sl2-one-boost-wolfram.txt

<!-- CLAIMS: C-003 -->
Use TeX Live with PGFPlots and Markdown to build the figure and the two notes in a scratch directory containing the three TeX files of stem sl2_one_boost_shape_tail (DS-G98m).

<!-- CLAIMS: C-004 -->
    sed -n '/^minus_log_damping,/,$p' /tmp/sl2-one-boost-rust.txt \
      > sl2_one_boost_shape_tail_figure.csv
    pdflatex -halt-on-error sl2_one_boost_shape_tail_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_one_boost_shape_tail.tex
    pdflatex -halt-on-error -shell-escape sl2_one_boost_shape_tail_provenance.tex
