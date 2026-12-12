# Provenance of the centered volume and curvature fields

<!-- CLAIMS: C-001 -->
DS-G98u was derived and replayed on 11 December 2026. It extends the scalar phase calculation to random distributions by weighted cumulants and a Fourier tightness estimate. The limiting complex law is obtained by the continuous zero-mode phase. The two computations check finite-mesh volume cumulants and exact characteristic-function values on trigonometric probes in the given convention (DS-G97s, DS-G98t, DS-G98u).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-volume-curvature-replay.XXXXXX)
    m=code/rust/sl2_all_link_limit/Cargo.toml
    cargo build --offline --locked --release --manifest-path "$m" \
      --bin sl2_volume_curvature_field_limit
    cargo run --offline --locked --release --manifest-path "$m" \
      --bin sl2_volume_curvature_field_limit > /tmp/sl2-volume-curvature-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_volume_curvature_field_limit.wl \
      > /tmp/sl2-volume-curvature-wolfram.txt

<!-- CLAIMS: C-003 -->
Use TeX Live with PGFPlots and Markdown in a scratch directory containing the three TeX files listed below (DS-G98u).

<!-- CLAIMS: C-004 -->
    sed -n '/^probe_strength,log_characteristic/,$p' /tmp/sl2-volume-curvature-rust.txt \
      > sl2_volume_curvature_field_limit_figure.csv
    pdflatex -halt-on-error sl2_volume_curvature_field_limit_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_volume_curvature_field_limit.tex
    pdflatex -halt-on-error -shell-escape sl2_volume_curvature_field_limit_provenance.tex
