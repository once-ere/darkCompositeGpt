# Provenance of the joint coframe radial limit

<!-- CLAIMS: C-001 -->
DS-G98h was derived and executed on 11 December 2026. The inputs are the signed complementary minors of the time-gauge pure Einstein–Cartan lattice action, the Lebesgue coframe density after the boost quotient, and link Haar density. The Jacobian is checked directly by Rust and symbolically by Wolfram. The rotation witness uses a deterministic sequence with seed 27. Rust checks its rotation rank modulo 101 up to size four, and Wolfram independently finds the exact rank up to size three. Both check the nonproportional cofactor condition and evaluate the normalized cosmological test (DS-G97f, DS-G98g, DS-G98h).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-radial-replay.XXXXXX)
    m=code/rust/sl2_shift_constraint/Cargo.toml
    cargo run --locked --offline --release --manifest-path "$m" \
      --bin sl2_coframe_radial_limit > /tmp/sl2-radial-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_coframe_radial_limit.wl \
      > /tmp/sl2-radial-wolfram.txt
    SL2_RADIAL_WITNESS=1 "$kernel" -noprompt -script \
      code/wolfram/sl2_lapse_constraint.wl > /tmp/sl2-radial-rank.txt

<!-- CLAIMS: C-003 -->
Each Rust row in the figure table gives the real and imaginary parts of the normalized two-variable transform. For the figure, place the three LaTeX sources with stem sl2_coframe_radial_limit in a temporary directory and use TeX Live with PGFPlots and Markdown (DS-G98h).

<!-- CLAIMS: C-004 -->
    sed -n '/^cosmological_phase,/,$p' /tmp/sl2-radial-rust.txt \
      > sl2_coframe_radial_limit_figure.csv
    pdflatex -halt-on-error sl2_coframe_radial_limit_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_coframe_radial_limit.tex
    pdflatex -halt-on-error -shell-escape sl2_coframe_radial_limit_provenance.tex
