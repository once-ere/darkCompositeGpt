# Provenance of the one-boost finite part

<!-- CLAIMS: C-001 -->
DS-G98n was derived and replayed on 11 December 2026 from the one-root linear shape density of DS-G98l and the boost and Haar formulas of DS-G98m. The proof uses a shape chart on the unit sphere, smooth division by $t$ in the restricted phase, and an integrable bound after subtracting the endpoint density at the running shift variance. Rust uses composite midpoint quadrature after squaring the integration coordinate. Wolfram uses adaptive quadrature with exact inputs and 35 working digits. The two replays also evaluate a standard normal integral for the dependence on the shift cutoff (DS-G98l, DS-G98m, DS-G98n).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-boost-finite-replay.XXXXXX)
    m=code/rust/sl2_shift_constraint/Cargo.toml
    cargo run --offline --locked --release --manifest-path "$m" \
      --bin sl2_boost_tail_finite_part > /tmp/sl2-boost-finite-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_boost_tail_finite_part.wl \
      > /tmp/sl2-boost-finite-wolfram.txt

<!-- CLAIMS: C-003 -->
Build from a scratch directory containing the three TeX files of stem sl2_boost_tail_finite_part. Use TeX Live with PGFPlots and Markdown (DS-G98n).

<!-- CLAIMS: C-004 -->
    sed -n '/^minus_log10_damping,/,$p' /tmp/sl2-boost-finite-rust.txt \
      > sl2_boost_tail_finite_part_figure.csv
    pdflatex -halt-on-error sl2_boost_tail_finite_part_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_boost_tail_finite_part.tex
    pdflatex -halt-on-error -shell-escape sl2_boost_tail_finite_part_provenance.tex
