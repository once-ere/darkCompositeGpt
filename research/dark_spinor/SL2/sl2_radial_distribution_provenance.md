# Provenance of the radial distribution test

<!-- CLAIMS: C-001 -->
DS-G98j was derived and executed on 11 December 2026. It starts from the curvature-first pairing for the pure Einstein–Cartan action with lapse, shift and spatial radius integrated. The compact test families exhibit growth in the distributional pairing and obstruct representing it by a locally finite complex measure. Rust checks the Gaussian version from a closed expression and a real quadrature for its imaginary part. Wolfram evaluates the Gaussian pairing independently using the imaginary error function and checks its scaled limits (DS-G98h, DS-G98j).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-radial-dist.XXXXXX)
    m=code/rust/sl2_shift_constraint/Cargo.toml
    cargo run --locked --offline --release --manifest-path "$m" \
      --bin sl2_radial_distribution > /tmp/sl2-radial-dist-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_radial_distribution.wl \
      > /tmp/sl2-radial-dist-wolfram.txt

<!-- CLAIMS: C-003 -->
The Gaussian normalization is $(2\pi)^{3/2}$. The Rust figure table divides the uncoupled result by $n^3$ and the negative imaginary part at $c=1$ by $n^2$. To build the figure, use a scratch directory with the three LaTeX sources of stem sl2_radial_distribution and TeX Live with PGFPlots and Markdown (DS-G98j).

<!-- CLAIMS: C-004 -->
    sed -n '/^test_scale,/,$p' /tmp/sl2-radial-dist-rust.txt \
      > sl2_radial_distribution_figure.csv
    pdflatex -halt-on-error sl2_radial_distribution_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_radial_distribution.tex
    pdflatex -halt-on-error -shell-escape sl2_radial_distribution_provenance.tex
