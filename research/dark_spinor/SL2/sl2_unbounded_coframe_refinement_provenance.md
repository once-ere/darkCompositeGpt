# Provenance of the unbounded coframe phase limit

<!-- CLAIMS: C-001 -->
DS-G98t was derived and replayed on 11 December 2026. It uses the two positive damping factors with independent normalization, reexpresses the minors and volume in the rescaled Gaussian coframe, and applies the variance calculation and bounded-degree cumulant argument under refinement. Rust computes products of complementary-minor monomials directly and evaluates the compact norm probability by a positive series. Wolfram constructs the full symbolic minor arrays and computes normal, chi, and gamma moments (DS-G97s, DS-G98h, DS-G98t).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-unbounded-coframe-replay.XXXXXX)
    m=code/rust/sl2_all_link_limit/Cargo.toml
    cargo build --offline --locked --release --manifest-path "$m" \
      --bin sl2_unbounded_coframe_refinement
    cargo run --offline --locked --release --manifest-path "$m" \
      --bin sl2_unbounded_coframe_refinement > /tmp/sl2-unbounded-coframe-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_unbounded_coframe_refinement.wl \
      > /tmp/sl2-unbounded-coframe-wolfram.txt

<!-- CLAIMS: C-003 -->
Use TeX Live with PGFPlots and Markdown in a scratch directory with the three TeX files listed below (DS-G98t).

<!-- CLAIMS: C-004 -->
    sed -n '/^centered_cosmological_coupling,/,$p' /tmp/sl2-unbounded-coframe-rust.txt \
      > sl2_unbounded_coframe_refinement_figure.csv
    pdflatex -halt-on-error sl2_unbounded_coframe_refinement_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_unbounded_coframe_refinement.tex
    pdflatex -halt-on-error -shell-escape sl2_unbounded_coframe_refinement_provenance.tex
