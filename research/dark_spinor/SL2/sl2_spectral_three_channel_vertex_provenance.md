# Provenance of the three-channel off-shell vertex

<!-- CLAIMS: C-001 -->
DS-B98a was derived and replayed on 11 December 2026. The vertex is the variation of the common first-exchange inverse, with one constant subtraction at zero momenta. Rust integrates the positive spectral measure through the common spectral module. Wolfram checks the Dirac algebra in exact matrices and evaluates the same spacelike covariances by subtracting their simple Euclidean poles. The parallel trace is compared with the independently integrated wavefunction correction (DS-B99q, DS-B99t, DS-B99z, DS-B98a).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-three-channel-vertex-replay.XXXXXX)
    m=code/rust/sl2_temporal_gap_response/Cargo.toml
    cargo build --offline --locked --release --manifest-path "$m" \
      --bin sl2_spectral_three_channel_vertex
    cargo run --offline --locked --release --manifest-path "$m" \
      --bin sl2_spectral_three_channel_vertex > /tmp/sl2-three-channel-vertex-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_spectral_three_channel_vertex.wl \
      > /tmp/sl2-three-channel-vertex-wolfram.txt

<!-- CLAIMS: C-003 -->
Use TeX Live with PGFPlots and Markdown from a scratch directory containing the three TeX files below (DS-B98a).

<!-- CLAIMS: C-004 -->
    sed -n '/^p_squared,dirac_transverse,/,$p' /tmp/sl2-three-channel-vertex-rust.txt \
      > sl2_spectral_three_channel_vertex_figure.csv
    pdflatex -halt-on-error sl2_spectral_three_channel_vertex_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_spectral_three_channel_vertex.tex
    pdflatex -halt-on-error -shell-escape sl2_spectral_three_channel_vertex_provenance.tex
