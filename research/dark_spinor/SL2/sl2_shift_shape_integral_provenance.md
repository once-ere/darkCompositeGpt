# Provenance of the shift-shape cutoff calculation

<!-- CLAIMS: C-001 -->
DS-G98l was derived and executed on 11 December 2026. It treats a single site's rescaled shift in the time-gauge Einstein–Cartan action and integrates the spatial coframe shape with sphere surface area. The Gram matrix is checked independently in Rust and Wolfram. The analytic shape density and local rank-defect estimate yield the cutoff statement. The replays evaluate the damped isotropic example using two different radial variables (DS-G98f, DS-G98h, DS-G98l).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-shape-replay.XXXXXX)
    m=code/rust/sl2_shift_constraint/Cargo.toml
    cargo run --offline --locked --release --manifest-path "$m" \
      --bin sl2_shift_shape_integral > /tmp/sl2-shape-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_shift_shape_integral.wl \
      > /tmp/sl2-shape-wolfram.txt

<!-- CLAIMS: C-003 -->
The undamped isotropic check is approximately $5.481187125$, with the damping sweep reported relative to that value. To build the figure, use TeX Live with PGFPlots in a temporary directory containing the three TeX files of stem sl2_shift_shape_integral (DS-G98l).

<!-- CLAIMS: C-004 -->
    sed -n '/^damping,/,$p' /tmp/sl2-shape-rust.txt \
      > sl2_shift_shape_integral_figure.csv
    pdflatex -halt-on-error sl2_shift_shape_integral_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_shift_shape_integral.tex
    pdflatex -halt-on-error -shell-escape sl2_shift_shape_integral_provenance.tex
