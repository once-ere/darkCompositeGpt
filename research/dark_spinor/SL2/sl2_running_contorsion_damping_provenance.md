# Provenance of running-coupling contorsion damping

<!-- CLAIMS: C-001 -->
DS-G98v was derived and replayed on 11 December 2026. It uses the Einstein–Cartan quadratic contorsion convention and the local counterterm for independent axial matching. It keeps the cell volume in the precision and takes the damping, curvature coupling and contact matching along the same refinement path. Rust evaluates the exact residual using the two current norms. Wolfram independently solves the full Gaussian linear system (DS-G97g, DS-B99x, DS-G98v).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-running-contorsion-replay.XXXXXX)
    m=code/rust/sl2_contorsion_contour/Cargo.toml
    cargo build --offline --locked --release --manifest-path "$m" \
      --bin sl2_running_contorsion_damping
    cargo run --offline --locked --release --manifest-path "$m" \
      --bin sl2_running_contorsion_damping > /tmp/sl2-running-contorsion-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_running_contorsion_damping.wl \
      > /tmp/sl2-running-contorsion-wolfram.txt

<!-- CLAIMS: C-003 -->
Use TeX Live with PGFPlots and Markdown in a scratch directory containing the three TeX files below (DS-G98v).

<!-- CLAIMS: C-004 -->
    cp /tmp/sl2-running-contorsion-rust.txt sl2_running_contorsion_damping_figure.csv
    pdflatex -halt-on-error sl2_running_contorsion_damping_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_running_contorsion_damping.tex
    pdflatex -halt-on-error -shell-escape sl2_running_contorsion_damping_provenance.tex
