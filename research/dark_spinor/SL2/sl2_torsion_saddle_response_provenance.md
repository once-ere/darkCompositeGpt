# Provenance of the common torsion-saddle response

<!-- CLAIMS: C-001 -->
DS-B99n was derived and executed on 11 December 2026. It extends the torsion-derived singlet saddle to its scalar and pseudoscalar directions and the vector number current, with one spectrally regulated parity-even determinant. Rust reuses the homogeneous gap solver and evaluates the response integrals by Gaussian quadrature. Wolfram checks the matrix Hessian traces, determines the same gap independently, and uses adaptive quadrature for the three benchmark responses (DS-B99m, DS-B99n).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-saddle-response.XXXXXX)
    m=code/rust/sl2_temporal_gap_response/Cargo.toml
    cargo run --locked --offline --release --manifest-path "$m" \
      --bin sl2_torsion_saddle_response > /tmp/sl2-saddle-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_torsion_saddle_response.wl \
      > /tmp/sl2-saddle-wolfram.txt

<!-- CLAIMS: C-003 -->
The benchmark responses are per Dirac component. To build the figure, use a temporary directory containing the three TeX sources of stem sl2_torsion_saddle_response, with TeX Live, PGFPlots and Markdown (DS-B99n).

<!-- CLAIMS: C-004 -->
    sed -n '/^cutoff,/,$p' /tmp/sl2-saddle-rust.txt \
      > sl2_torsion_saddle_response_figure.csv
    pdflatex -halt-on-error sl2_torsion_saddle_response_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_torsion_saddle_response.tex
    pdflatex -halt-on-error -shell-escape sl2_torsion_saddle_response_provenance.tex
