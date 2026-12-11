# Replay DS-G97u

From the project root run:

```sh
s=research/dark_spinor/SL2
cargo run --manifest-path "$s/code/rust/sl2_fixed_coupling_bound/Cargo.toml" --release --locked --offline
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script "$s/code/wolfram/sl2_fixed_coupling_bound.wl"
```

The Rust crate has no external dependencies. It enumerates the selected
link neighborhoods, checks the exact aligned and opposite boost products,
and computes the aligned phase modulus. Wolfram independently checks the
matrix products and radial phase. The two text outputs in SL2/results
record the results. The full-lattice bound comes from the conditional
factorization proof in the accompanying result. The numerical table is
the phase modulus of the selected aligned face alone.

For the plot, use TeX Live with PGFPlots and run from the project root:

```sh
s=research/dark_spinor/SL2
build=$(mktemp -d)
cp "$s/sl2_fixed_coupling_bound_figure.tex" "$s/results/sl2_fixed_coupling_bound_figure.csv" "$build/"
(cd "$build" && pdflatex -halt-on-error -interaction=nonstopmode sl2_fixed_coupling_bound_figure.tex)
open "$build/sl2_fixed_coupling_bound_figure.pdf"
```

The figure CSV begins with the header of the table printed by Rust.
