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

## Replay DS-G97y parallel and lattice transport

From the project root run the two independent checks:

```sh
s=research/dark_spinor/SL2
export CARGO_TARGET_DIR=$(mktemp -d)
cargo run --manifest-path "$s/code/rust/sl2_coframe_marginal/Cargo.toml" --release --locked --offline --bin sl2_parallel_transport
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script "$s/code/wolfram/sl2_parallel_transport.wl"
```

Compare the output with sl2_parallel_transport_rust.txt and
sl2_parallel_transport_wolfram.txt in SL2/results. Rust checks the frame
components, the spin signs and the matrix loop with distinct vertex frame
changes. Wolfram additionally checks the covariant derivative in the rotating
basis and the second-order expansion of the smooth plaquette.

To rebuild the frame and plaquette diagrams using TeX Live and TikZ:

```sh
s=research/dark_spinor/SL2
build=$(mktemp -d)
cp "$s/sl2_measure_tutorial_frames.tex" "$s/sl2_measure_tutorial_plaquette.tex" "$build/"
(cd "$build" && pdflatex -halt-on-error -interaction=nonstopmode sl2_measure_tutorial_frames.tex)
(cd "$build" && pdflatex -halt-on-error -interaction=nonstopmode sl2_measure_tutorial_plaquette.tex)
open "$build/sl2_measure_tutorial_frames.pdf" "$build/sl2_measure_tutorial_plaquette.pdf"
```

## Replay DS-G98a teaching examples and diagrams

Run these commands from the project root:

```sh
s=research/dark_spinor/SL2
export CARGO_TARGET_DIR=$(mktemp -d)
cargo run --manifest-path "$s/code/rust/sl2_coframe_marginal/Cargo.toml" --release --locked --offline --bin sl2_fiber_examples
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script "$s/code/wolfram/sl2_fiber_examples.wl"
```

Compare with sl2_fiber_examples_rust.txt and sl2_fiber_examples_wolfram.txt
in SL2/results. The example calculations check the two circle tangents,
the action of a dual basis on a displacement, and the four-state coframe
marginal. The diagrams draw these checked values.

To compile the three standalone diagrams, run from the repository root:

```sh
s=research/dark_spinor/SL2
build=$(mktemp -d)
for name in tangent_fibers coframe_units weight_table; do
  cp "$s/sl2_measure_tutorial_$name.tex" "$build/"
  (cd "$build" && pdflatex -halt-on-error -interaction=nonstopmode "sl2_measure_tutorial_$name.tex")
done
open "$build"/sl2_measure_tutorial_{tangent_fibers,coframe_units,weight_table}.pdf
```
