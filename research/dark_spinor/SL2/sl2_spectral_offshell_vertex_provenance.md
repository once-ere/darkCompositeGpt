# Provenance of the off-shell spectral vertex

<!-- CLAIMS: C-001 -->
DS-B99t was derived and replayed on 11 December 2026. The finite exchange is obtained by differentiating the first inverse correction and subtracting the vertex at zero momentum before integrating. Rust evaluates the covariance via the positive spectral measure. Wolfram uses the pole-subtracted Euclidean inverse and independently checks the gamma trace with explicit matrices. The parallel trace provides a replay of the Ward relation against the first-exchange vector self-energy (DS-B99q, DS-B99s, DS-B99t).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-offshell-vertex-replay.XXXXXX)
    m=code/rust/sl2_temporal_gap_response/Cargo.toml
    cargo build --offline --locked --release --manifest-path "$m" \
      --bin sl2_spectral_offshell_vertex
    cargo run --offline --locked --release --manifest-path "$m" \
      --bin sl2_spectral_offshell_vertex > /tmp/sl2-offshell-vertex-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_spectral_offshell_vertex.wl \
      > /tmp/sl2-offshell-vertex-wolfram.txt

<!-- CLAIMS: C-003 -->
Build in a scratch directory containing the three TeX files listed below, using TeX Live with PGFPlots and Markdown (DS-B99t).

<!-- CLAIMS: C-004 -->
    sed -n '/^p_squared,perpendicular_trace,/,$p' /tmp/sl2-offshell-vertex-rust.txt \
      > sl2_spectral_offshell_vertex_figure.csv
    pdflatex -halt-on-error sl2_spectral_offshell_vertex_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_spectral_offshell_vertex.tex
    pdflatex -halt-on-error -shell-escape sl2_spectral_offshell_vertex_provenance.tex
