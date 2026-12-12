# Provenance of the three-channel screening integral

<!-- CLAIMS: C-001 -->
DS-B98b was derived and replayed on 11 December 2026. It applies the overlapping vertex subtractions to the common amplitude, phase and vector exchanges. Rust uses shared real Clifford generators and exact transfer Taylor coefficients. Wolfram evaluates the same matrices and current contractions by independent exact arithmetic. This is a conserving fixed-order construction with prescribed covariances (DS-B99v, DS-B99z, DS-B98a, DS-B98b).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-three-channel-screening-replay.XXXXXX)
    m=code/rust/sl2_temporal_gap_response/Cargo.toml
    cargo build --offline --locked --release --manifest-path "$m" \
      --bin sl2_three_channel_screening
    cargo run --offline --locked --release --manifest-path "$m" \
      --bin sl2_three_channel_screening > /tmp/sl2-three-channel-screening-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_three_channel_screening.wl \
      > /tmp/sl2-three-channel-screening-wolfram.txt

<!-- CLAIMS: C-003 -->
Use TeX Live with PGFPlots and Markdown from a scratch directory containing the three TeX files below (DS-B98b).

<!-- CLAIMS: C-004 -->
    sed -n '/^r,scaled_vertex_single,/,$p' /tmp/sl2-three-channel-screening-rust.txt \
      > sl2_three_channel_screening_figure.csv
    pdflatex -halt-on-error sl2_three_channel_screening_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_three_channel_screening.tex
    pdflatex -halt-on-error -shell-escape sl2_three_channel_screening_provenance.tex
