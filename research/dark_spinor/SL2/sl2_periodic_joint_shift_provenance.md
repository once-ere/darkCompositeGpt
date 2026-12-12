# Provenance of the periodic joint shift calculation

<!-- CLAIMS: C-001 -->
DS-G98o was derived and replayed on 11 December 2026. It extends the one-site shape density of DS-G98l to all shifts on a fixed periodic lattice on compact supports where the rotation maps of all timelike plaquettes have surjective derivatives. The proof combines a conditional product Haar coordinate change with Hölder's inequality, omitting one time layer at a time. Rust verifies the cyclic recurrence with floating-point products, and Wolfram independently reconstructs the links with exact rational matrix products and inverses. The overlap of the two replays checks matrix ordering and the periodic closure relation (DS-G98f, DS-G98h, DS-G98l, DS-G98o).

## Terminal replay

<!-- CLAIMS: C-002 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
    export CARGO_TARGET_DIR=$(mktemp -d /tmp/sl2-periodic-shift-replay.XXXXXX)
    m=code/rust/sl2_shift_constraint/Cargo.toml
    cargo run --offline --locked --release --manifest-path "$m" \
      --bin sl2_periodic_joint_shift > /tmp/sl2-periodic-shift-rust.txt
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script code/wolfram/sl2_periodic_joint_shift.wl \
      > /tmp/sl2-periodic-shift-wolfram.txt

<!-- CLAIMS: C-003 -->
Use TeX Live with TikZ and Markdown in a scratch directory containing the three TeX files of stem sl2_periodic_joint_shift (DS-G98o).

<!-- CLAIMS: C-004 -->
    pdflatex -halt-on-error sl2_periodic_joint_shift_figure.tex
    pdflatex -halt-on-error -shell-escape sl2_periodic_joint_shift.tex
    pdflatex -halt-on-error -shell-escape sl2_periodic_joint_shift_provenance.tex
