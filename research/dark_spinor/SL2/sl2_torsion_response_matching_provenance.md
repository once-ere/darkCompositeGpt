# Provenance of the torsion-saddle response matching

<!-- CLAIMS: C-001 -->
DS-B99o was derived and executed on 11 December 2026. It matches the amplitude value, the phase slope and the vector slope in the same flat broken saddle of the parity-even projected Dirac determinant. The matching numbers are explicit reference inputs. Rust computes and brackets the zeros from the subtracted loop integrals. Wolfram checks the unweighted integral analytically, the weighted integral adaptively, and the finite-cutoff result by adding the uncombined local terms (DS-B99m, DS-B99n, DS-B99o).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-match-replay.XXXXXX)
    m=code/rust/sl2_temporal_gap_response/Cargo.toml
    cargo run --offline --locked --release --manifest-path "$m" \
      --bin sl2_torsion_response_matching > /tmp/sl2-match-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_torsion_response_matching.wl \
      > /tmp/sl2-match-wolfram.txt

<!-- CLAIMS: C-003 -->
The zeros are for $s=Q^2$. For the figure use TeX Live with PGFPlots and Markdown in a scratch directory containing the three TeX files of stem sl2_torsion_response_matching (DS-B99o).

<!-- CLAIMS: C-004 -->
    sed -n '/^s,/,$p' /tmp/sl2-match-rust.txt \
      > sl2_torsion_response_matching_figure.csv
    pdflatex -halt-on-error sl2_torsion_response_matching_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_torsion_response_matching.tex
    pdflatex -halt-on-error -shell-escape sl2_torsion_response_matching_provenance.tex
