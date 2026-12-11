# Replay DS-G97t

From the repository root, run:

```sh
s=research/dark_spinor/SL2
cargo run --manifest-path "$s/code/rust/sl2_holonomy_limit/Cargo.toml" --release --locked --offline
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script "$s/code/wolfram/sl2_holonomy_limit.wl"
```

The Rust code needs stable Rust and Cargo. It uses no external crates and
samples one million plaquettes per damping value. Wolfram derives exact
moments and independently draws 200,000 samples of the limiting law.
The sampled second moment converges slowly because the product has a long
tail. Compare the results with `sl2_holonomy_limit_rust.txt` and
`sl2_holonomy_limit_wolfram.txt` in `SL2/results`.

The figure needs TeX Live with PGFPlots. From the repository root:

```sh
s=research/dark_spinor/SL2
build=$(mktemp -d)
cp "$s/sl2_holonomy_limit_figure.tex" "$s/results/sl2_holonomy_limit_figure.csv" "$build/"
(cd "$build" && pdflatex -halt-on-error -interaction=nonstopmode sl2_holonomy_limit_figure.tex)
open "$build/sl2_holonomy_limit_figure.pdf"
```

The graph uses the positive-damping rows of the Rust output. The compact
event is that the unscaled plaquette radial cosine is at most ten.
