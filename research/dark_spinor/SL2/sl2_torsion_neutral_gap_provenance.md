# Provenance of the torsion-derived neutral saddle

<!-- CLAIMS: C-001 -->
DS-B99m was derived and executed on 11 December 2026. The input is the local axial contact from the project's elimination of auxiliary Einstein–Cartan contorsion. The singlet coefficient follows from a Dirac-index exchange and projection onto the internal trace of one triplet. The saddle uses flat geometry, zero bare fermion mass, one projected channel, and specified Pauli–Villars masses. Rust checks the complete index identity with Gaussian integers, which are complex numbers with integer real and imaginary parts, and solves the gap by bisection. Wolfram checks the Clifford tensor, the radial loop and the gap using independent exact and adaptive calculations (DS-G97e, DS-B99m).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-torsion-gap.XXXXXX)
    m=code/rust/sl2_temporal_gap_response/Cargo.toml
    cargo run --locked --offline --release --manifest-path "$m" \
      --bin sl2_torsion_neutral_gap > /tmp/sl2-torsion-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_torsion_neutral_gap.wl \
      > /tmp/sl2-torsion-wolfram.txt

<!-- CLAIMS: C-003 -->
The gap output is the ratio to the regulator mass. For the figure, use a scratch directory containing the three LaTeX sources of stem sl2_torsion_neutral_gap and TeX Live with PGFPlots and Markdown (DS-B99m).

<!-- CLAIMS: C-004 -->
    sed -n '/^coupling_ratio,/,$p' /tmp/sl2-torsion-rust.txt \
      > sl2_torsion_neutral_gap_figure.csv
    pdflatex -halt-on-error sl2_torsion_neutral_gap_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_torsion_neutral_gap.tex
    pdflatex -halt-on-error -shell-escape sl2_torsion_neutral_gap_provenance.tex
