# Provenance of the subtracted first screening correction

<!-- CLAIMS: C-001 -->
DS-B99v was derived and replayed on 11 December 2026. It combines the fixed-exchange self-energy and off-shell vertex with the outer transfer subtraction. The treatment of overlapping subtractions follows the standard Taylor forest terminology, with the explicit integrability proof supplied by the three momentum regions. For general background see [Klaus Sibold, Bogoliubov–Parasiuk–Hepp–Zimmermann renormalization scheme](https://www.scholarpedia.org/article/BPHZ_framework). Rust evaluates Taylor coefficients in the real Clifford algebra and Wolfram independently uses exact four-by-four matrices (DS-B99q, DS-B99s, DS-B99t, DS-B99v).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-screening-forest-replay.XXXXXX)
    m=code/rust/sl2_temporal_gap_response/Cargo.toml
    cargo build --offline --locked --release --manifest-path "$m" \
      --bin sl2_spectral_screening_forest
    cargo run --offline --locked --release --manifest-path "$m" \
      --bin sl2_spectral_screening_forest > /tmp/sl2-screening-forest-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_spectral_screening_forest.wl \
      > /tmp/sl2-screening-forest-wolfram.txt

<!-- CLAIMS: C-003 -->
Use TeX Live with PGFPlots and Markdown in a scratch directory containing the three TeX files below (DS-B99v).

<!-- CLAIMS: C-004 -->
    sed -n '/^r,one_subtraction,/,$p' /tmp/sl2-screening-forest-rust.txt \
      > sl2_spectral_screening_forest_figure.csv
    pdflatex -halt-on-error sl2_spectral_screening_forest_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_spectral_screening_forest.tex
    pdflatex -halt-on-error -shell-escape sl2_spectral_screening_forest_provenance.tex
