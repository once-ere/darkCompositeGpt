# Provenance of the joint lapse and shift cutoff removal

<!-- CLAIMS: C-001 -->
DS-G98g was derived and executed on 11 December 2026 for the pure Einstein–Cartan lattice phase at zero cosmological coupling. It uses the signed coframe minors and the chosen Lebesgue density in time gauge. Rust assembles integer rotations of the four links around each face and verifies rank by elimination modulo 101. Wolfram obtains exact rank independently using periodic difference matrices. Rust evaluates the Gaussian transform of the oriented lapse test and Wolfram independently integrates the complex denominator before taking the boundary value (DS-G98f, DS-G98g).

## Terminal replay

<!-- CLAIMS: C-002 -->
Use a terminal with stable Rust and Cargo and the installed Wolfram application.

<!-- CLAIMS: C-003 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-lapse-replay.XXXXXX)
    m=code/rust/sl2_shift_constraint/Cargo.toml
    cargo run --offline --locked --release --manifest-path "$m" \
      --bin sl2_lapse_constraint > /tmp/sl2-lapse-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_lapse_constraint.wl \
      > /tmp/sl2-lapse-wolfram.txt

<!-- CLAIMS: C-004 -->
The first lines report ranks. The check of the positive-lapse transform gives about $5.013256549262+2.356194490192i$ at zero damping. Use the Rust table to build the figure in a scratch directory containing the three LaTeX sources with stem sl2_lapse_constraint (DS-G98g).

<!-- CLAIMS: C-005 -->
    sed -n '/^lapse_damping,/,$p' /tmp/sl2-lapse-rust.txt \
      > sl2_lapse_constraint_figure.csv
    pdflatex -halt-on-error sl2_lapse_constraint_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_lapse_constraint.tex
    pdflatex -halt-on-error -shell-escape sl2_lapse_constraint_provenance.tex
