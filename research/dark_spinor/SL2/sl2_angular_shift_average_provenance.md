# Provenance of the independent angular estimate

<!-- CLAIMS: C-001 -->
DS-G98s was derived and replayed on 11 December 2026. It combines two incident coframe Jacobians with independent polar rotations of the two bounding spatial spectator links. The normal bound is uniform in the Gaussian shift variances. Rust integrates the angular majorants in the logarithmic radial variable. Wolfram uses exact angular primitives and independently integrates in the radial cosine (DS-G98l, DS-G98m, DS-G98p, DS-G98s).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-angular-shift-replay.XXXXXX)
    m=code/rust/sl2_shift_constraint/Cargo.toml
    cargo build --offline --locked --release --manifest-path "$m" --bin sl2_angular_shift_average
    cargo run --offline --locked --release --manifest-path "$m" \
      --bin sl2_angular_shift_average > /tmp/sl2-angular-shift-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_angular_shift_average.wl \
      > /tmp/sl2-angular-shift-wolfram.txt

<!-- CLAIMS: C-003 -->
Use TeX Live with PGFPlots and Markdown from a scratch directory containing the three TeX files named below (DS-G98s).

<!-- CLAIMS: C-004 -->
    sed -n '/^log_C,independent_density,/,$p' /tmp/sl2-angular-shift-rust.txt \
      > sl2_angular_shift_average_figure.csv
    pdflatex -halt-on-error sl2_angular_shift_average_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_angular_shift_average.tex
    pdflatex -halt-on-error -shell-escape sl2_angular_shift_average_provenance.tex
