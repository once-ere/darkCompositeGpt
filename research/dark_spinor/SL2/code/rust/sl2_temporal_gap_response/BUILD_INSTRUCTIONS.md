# Replay DS-B97

Run these commands from the repository directory. The Rust build requires
stable Rust and Cargo. Keep the neighboring `sl2_normal_response` crate
in place for the constant-gap cross-check. Cargo uses only local sources.

```sh
s=research/dark_spinor/SL2
cargo run --manifest-path "$s/code/rust/sl2_temporal_gap_response/Cargo.toml" --release --locked --offline
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script "$s/code/wolfram/sl2_temporal_gap_response.wl"
```

Compare the Rust table and the independent Wolfram values with the two
`sl2_temporal_gap_response_*.txt` files under `SL2/results`. The initial
values at zero frequency use the analytic divided-response limit. Both
programs check the Pauli-matrix Ward contraction, the earlier constant-gap
response and the vanishing of the static transverse response. The Rust table
compares a constant gap with a specified rational gap that depends on frequency.

To reproduce the figure with TeX Live and PGFPlots, run from the repository root:

```sh
s=research/dark_spinor/SL2
build=$(mktemp -d)
cp "$s/sl2_temporal_gap_response_figure.tex" "$s/results/sl2_temporal_gap_response_rust.txt" "$build/"
(cd "$build" && pdflatex -halt-on-error -interaction=nonstopmode sl2_temporal_gap_response_figure.tex)
open "$build/sl2_temporal_gap_response_figure.pdf"
```
