# Replay DS-G97s

From the repository root, run the following in a terminal. Cargo and TeX Live
with PGFPlots are required for the Rust executable and plot. The independent
symbolic check uses the local Wolfram installation.

```sh
s=research/dark_spinor/SL2
cargo run --manifest-path "$s/code/rust/sl2_all_link_limit/Cargo.toml" --release --locked --offline
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script "$s/code/wolfram/sl2_all_link_limit.wl"
```

Compare the printed values with the two `sl2_all_link_limit_*.txt` files in
`results`. Rust checks both quadrature resolutions and works without any
external Cargo dependencies. Wolfram uses exact polynomial moments for the
coframes and Bessel functions for the radial moments. Both check the
conditional projections of the Lorentz matrix used in the variance proof.

To rebuild the plot from the saved numerical results, use a temporary directory.

```sh
s=research/dark_spinor/SL2
build=$(mktemp -d)
cp "$s/sl2_all_link_limit_figure.tex" "$s/results/sl2_all_link_limit_figure.csv" "$build/"
(cd "$build" && pdflatex -halt-on-error -interaction=nonstopmode sl2_all_link_limit_figure.tex)
open "$build/sl2_all_link_limit_figure.pdf"
```

The CSV contains the header and the five positive-spacing rows of the Rust
output. The analytical derivation and scope are given in
[the calculation](../../../sl2_all_link_limit.md), with
[provenance](../../../sl2_all_link_limit_provenance.md).
