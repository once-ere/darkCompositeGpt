# Provenance of the finite-lattice matter radial calculation

<!-- CLAIMS: C-001 -->
DS-B99j was derived and executed on 11 December 2026. It uses time-gauge coframe polar coordinates and a compact regular curvature chart, with a specified nearest-neighbour Dirac matrix including a background Abelian link angle. The proof works coefficient by coefficient in finite Grassmann sources. The four-site one-component hopping example checks the determinant and minor procedure after the radial integral. It is a finite algebraic replay of the radial method. Rust evaluates radial moments by midpoint integration with a square substitution and computes signed minors in momentum space. Wolfram computes the real-space determinant and independently integrates the moment polynomials (DS-G98h, DS-B99j).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-matter-replay.XXXXXX)
    m=code/rust/sl2_shift_constraint/Cargo.toml
    cargo run --locked --offline --release --manifest-path "$m" \
      --bin sl2_matter_radial_limit > /tmp/sl2-matter-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_matter_radial_limit.wl \
      > /tmp/sl2-matter-wolfram.txt

<!-- CLAIMS: C-003 -->
The first line of the Rust output gives the second derivative of the logarithm of the radial partition at zero holonomy. The next four data rows give the integrated Fourier propagator. Use the phase table for the figure as follows from a scratch directory containing the three LaTeX sources with stem sl2_matter_radial_limit (DS-B99j).

<!-- CLAIMS: C-004 -->
    sed -n '/^phase,/,$p' /tmp/sl2-matter-rust.txt \
      > sl2_matter_radial_limit_figure.csv
    pdflatex -halt-on-error sl2_matter_radial_limit_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_matter_radial_limit.tex
    pdflatex -halt-on-error -shell-escape sl2_matter_radial_limit_provenance.tex
