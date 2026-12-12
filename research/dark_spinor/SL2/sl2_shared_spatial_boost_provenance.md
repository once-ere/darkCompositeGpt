# Provenance of the shared spatial-link rapidity estimate

<!-- CLAIMS: C-001 -->
DS-G98p was derived and replayed on 11 December 2026. It uses the plaquette ordering of DS-G98o and the one-site shape Jacobian and Lorentz boost estimates of DS-G98l and DS-G98m. The proof applies both incident Jacobian factors before integrating the active link. Rust evaluates the scaled radial tail in a bounded variable. Wolfram obtains both incident rotation rows from matrix products and evaluates the original radial integral (DS-G98l, DS-G98m, DS-G98o, DS-G98p).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-shared-spatial-replay.XXXXXX)
    m=code/rust/sl2_shift_constraint/Cargo.toml
    cargo run --offline --locked --release --manifest-path "$m" \
      --bin sl2_shared_spatial_boost > /tmp/sl2-shared-spatial-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_shared_spatial_boost.wl \
      > /tmp/sl2-shared-spatial-wolfram.txt

<!-- CLAIMS: C-003 -->
Use TeX Live with PGFPlots and Markdown in a scratch directory containing the three TeX files of stem sl2_shared_spatial_boost (DS-G98p).

<!-- CLAIMS: C-004 -->
    sed -n '/^C0,scaled_tail,/,$p' /tmp/sl2-shared-spatial-rust.txt \
      > sl2_shared_spatial_boost_figure.csv
    pdflatex -halt-on-error sl2_shared_spatial_boost_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_shared_spatial_boost.tex
    pdflatex -halt-on-error -shell-escape sl2_shared_spatial_boost_provenance.tex
