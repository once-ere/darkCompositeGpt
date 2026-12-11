# Replay DS-G97z

Run from the project root:

```sh
s=research/dark_spinor/SL2
export CARGO_TARGET_DIR=$(mktemp -d)
cargo run --manifest-path "$s/code/rust/sl2_metric_composite/Cargo.toml" --release --locked --offline
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script "$s/code/wolfram/sl2_metric_composite.wl"
```

Compare the console values with sl2_metric_composite_rust.txt and
sl2_metric_composite_wolfram.txt in SL2/results. The Wolfram script uses
direct four-dimensional enumeration at smaller cutoffs. Rust counts
triple radii and uses those multiplicities in the Fourier convolution.
Both use mass 2 pi on the unit torus. The meanings of the columns are
given in the source comments and report.

Rebuild the figure with TeX Live and PGFPlots:

```sh
s=research/dark_spinor/SL2
build=$(mktemp -d)
cp "$s/sl2_metric_composite_figure.tex" "$s/results/sl2_metric_composite_figure.csv" "$build/"
(cd "$build" && pdflatex -halt-on-error -interaction=nonstopmode sl2_metric_composite_figure.tex)
open "$build/sl2_metric_composite_figure.pdf"
```

The figure CSV starts on line two of the Rust output.
