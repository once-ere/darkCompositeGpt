# Provenance of the regular coframe shift limit

<!-- CLAIMS: C-001 -->
DS-G98f was derived and executed on 11 December 2026. The input is the real time-gauge Einstein–Cartan lattice phase with coframe complementary minors and the Lorentz plaquette in the vector representation. The calculation integrates the three shift coordinates by their exact Fourier transform and tests when the link derivative of the resulting constraint map is onto. The open regular patch is exhibited at identity links with two distinct time slices of spatial coframes (DS-G97f, DS-G98f).

<!-- CLAIMS: C-002 -->
Rust checks the signed complementary minors and obtains ranks by real-space pivot elimination. Wolfram checks the coefficient by differentiating the inverse-coframe contraction, then independently builds the lattice difference matrices and computes exact ranks. The plotted rank fractions use the Fourier rank count for the constant coframe and the adjoint argument for the varying coframe. The terminal replay commands and figure data are part of this record (DS-G98f).

## Terminal replay

<!-- CLAIMS: C-003 -->
From the project directory, run the following. Stable Rust and Cargo build the check without network dependencies. The specified installed Wolfram application executes the exact check.

<!-- CLAIMS: C-004 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-shift-replay.XXXXXX)
    manifest=code/rust/sl2_shift_constraint/Cargo.toml
    cargo run --offline --locked --release \
        --manifest-path "$manifest" > /tmp/sl2-shift-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script \
        code/wolfram/sl2_shift_constraint.wl > /tmp/sl2-shift-wolfram.txt

<!-- CLAIMS: C-005 -->
The first three Rust lines report the coefficient and the two rank pairs. The Wolfram output provides the same quantities using a separate implementation. For the figure, copy the three LaTeX files with stem sl2_shift_constraint into a temporary directory, and from that directory run the following using TeX Live with PGFPlots and Markdown installed.

<!-- CLAIMS: C-006 -->
    sed -n '/^linear_size,/,$p' /tmp/sl2-shift-rust.txt > sl2_shift_constraint_figure.csv
    pdflatex -halt-on-error sl2_shift_constraint_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_shift_constraint.tex
    pdflatex -halt-on-error -shell-escape sl2_shift_constraint_provenance.tex
