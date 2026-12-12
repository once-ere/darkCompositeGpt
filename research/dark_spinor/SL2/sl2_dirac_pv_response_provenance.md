# Provenance of the Dirac one-loop cutoff calculation

<!-- CLAIMS: C-001 -->
DS-B99k was derived and executed on 11 December 2026. It uses one Euclidean Dirac fermion, a neutral pseudoscalar probe and an Abelian vector probe. The Pauli–Villars masses have squared differences of $\Lambda^2$ and $2\Lambda^2$ from the physical mass, with coefficients $1,-2,1$. Rust computes matched Feynman integrals and zeros with two Gaussian quadrature orders. Wolfram checks the Dirac traces, integrates a regulated radial example directly and independently locates the zeros. The physical mass and local matching coefficients are input data for the reference calculation (DS-B99k).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-dirac-pv-replay.XXXXXX)
    m=code/rust/sl2_temporal_gap_response/Cargo.toml
    cargo run --locked --offline --release --manifest-path "$m" \
      --bin sl2_dirac_pv_response > /tmp/sl2-dirac-pv-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_dirac_pv_response.wl \
      > /tmp/sl2-dirac-pv-wolfram.txt

<!-- CLAIMS: C-003 -->
The two zeros are for $s=Q^2$. For the figure build, place the three LaTeX sources with stem sl2_dirac_pv_response in a scratch directory, and use TeX Live with PGFPlots and Markdown (DS-B99k).

<!-- CLAIMS: C-004 -->
    sed -n '/^transfer_squared,/,$p' /tmp/sl2-dirac-pv-rust.txt \
      > sl2_dirac_pv_response_figure.csv
    pdflatex -halt-on-error sl2_dirac_pv_response_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_dirac_pv_response.tex
    pdflatex -halt-on-error -shell-escape sl2_dirac_pv_response_provenance.tex
