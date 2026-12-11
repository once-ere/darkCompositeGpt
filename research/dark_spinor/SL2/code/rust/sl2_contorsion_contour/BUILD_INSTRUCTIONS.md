# Replay DS-G97v

From the project root use a terminal with Cargo and the local Wolfram app:

```sh
s=research/dark_spinor/SL2
export CARGO_TARGET_DIR=$(mktemp -d)
cargo run --manifest-path "$s/code/rust/sl2_contorsion_contour/Cargo.toml" --release --locked --offline
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script "$s/code/wolfram/sl2_contorsion_contour.wl"
```

Compare the output with the two sl2_contorsion_contour output records in
SL2/results. The Rust executable checks the contour spectrum and evaluates
midpoint refinements after integrating the axial term in each cell. The
Wolfram script checks the covariance and polynomial symbolically and does an
independent adaptive integration over the coframe amplitude.

To rebuild the figure with TeX Live and PGFPlots:

```sh
s=research/dark_spinor/SL2
build=$(mktemp -d)
cp "$s/sl2_contorsion_contour_figure.tex" "$s/results/sl2_contorsion_contour_figure.csv" "$build/"
(cd "$build" && pdflatex -halt-on-error -interaction=nonstopmode sl2_contorsion_contour_figure.tex)
open "$build/sl2_contorsion_contour_figure.pdf"
```

The CSV is the table beginning on the second line of the saved Rust output.
The quantity plotted is the absolute error of the complex source factor.
