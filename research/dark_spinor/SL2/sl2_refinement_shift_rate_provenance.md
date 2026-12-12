# Provenance of the shift-cutoff refinement rate

<!-- CLAIMS: C-001 -->
DS-G98r was derived and replayed on 11 December 2026. Its starting point is the Gaussian shift transform and the sphere density of the linear shape projection. The calculation keeps the factors of the mesh width and the bare gravitational coefficient in this transform as the number of lattice sites increases. Rust verifies the constant-link plaquette and the conditional product rate using ordinary matrix arithmetic. Wolfram constructs symbolic rotations and computes the limiting Gram matrix and finite-mesh moments at high precision (DS-G98h, DS-G98l, DS-G98o, DS-G98r).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-refinement-shift-replay.XXXXXX)
    m=code/rust/sl2_shift_constraint/Cargo.toml
    cargo build --offline --locked --release --manifest-path "$m" \
      --bin sl2_refinement_shift_rate
    cargo run --offline --locked --release --manifest-path "$m" \
      --bin sl2_refinement_shift_rate > /tmp/sl2-refinement-shift-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_refinement_shift_rate.wl \
      > /tmp/sl2-refinement-shift-wolfram.txt

<!-- CLAIMS: C-003 -->
Use TeX Live with Markdown and PGFPlots in a scratch directory containing the three TeX files named below (DS-G98r).

<!-- CLAIMS: C-004 -->
    cp /tmp/sl2-refinement-shift-rust.txt sl2_refinement_shift_rate_figure.csv
    pdflatex -halt-on-error sl2_refinement_shift_rate_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_refinement_shift_rate.tex
    pdflatex -halt-on-error -shell-escape sl2_refinement_shift_rate_provenance.tex
