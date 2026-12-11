# Replay the coupled-measure example, DS-G97w

From the project root run:

```sh
s=research/dark_spinor/SL2
export CARGO_TARGET_DIR=$(mktemp -d)
cargo run --manifest-path "$s/code/rust/sl2_coframe_marginal/Cargo.toml" --release --locked --offline
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script "$s/code/wolfram/sl2_coframe_marginal.wl"
```

Rust uses only its standard library. Wolfram sums the complex weights as
exact expressions. The two output files in SL2/results are named
sl2_coframe_marginal_rust.txt and sl2_coframe_marginal_wolfram.txt.
The mixed expectation retains the signed link label. The coframe marginal
first sums over that link label.

## Replay the tutorial figures, DS-G97x

From the project root run:

```sh
s=research/dark_spinor/SL2
export CARGO_TARGET_DIR=$(mktemp -d)
cargo run --manifest-path "$s/code/rust/sl2_coframe_marginal/Cargo.toml" --release --locked --offline --bin sl2_measure_tutorial
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script "$s/code/wolfram/sl2_measure_tutorial.wl"
```

Compare with SL2/results/sl2_measure_tutorial_rust.txt and
SL2/results/sl2_measure_tutorial_wolfram.txt. The Rust table begins
on the third line of its output and supplies the Gaussian figure.
The complex-plane drawing uses the two vectors given on line two.

To build both figures with TeX Live and PGFPlots:

```sh
s=research/dark_spinor/SL2
build=$(mktemp -d)
cp "$s/sl2_measure_tutorial_gaussian.tex" "$s/sl2_measure_tutorial_phase.tex" "$s/results/sl2_measure_tutorial_gaussian.csv" "$build/"
(cd "$build" && pdflatex -halt-on-error -interaction=nonstopmode sl2_measure_tutorial_gaussian.tex)
(cd "$build" && pdflatex -halt-on-error -interaction=nonstopmode sl2_measure_tutorial_phase.tex)
open "$build/sl2_measure_tutorial_gaussian.pdf" "$build/sl2_measure_tutorial_phase.pdf"
```
