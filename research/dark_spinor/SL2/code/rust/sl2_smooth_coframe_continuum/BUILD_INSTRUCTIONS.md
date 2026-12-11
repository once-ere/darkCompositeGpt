# Replay DS-G98c

Open Terminal and run these commands from the project root.

```sh
cd /Users/nsh/Developer/github/darkCompositeGpt
export CARGO_TARGET_DIR="$(mktemp -d /tmp/sl2-smooth-target.XXXXXX)"
cd research/dark_spinor/SL2
cargo run --locked --release --manifest-path code/rust/sl2_smooth_coframe_continuum/Cargo.toml > /tmp/sl2-smooth-rust.txt
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script code/wolfram/sl2_smooth_coframe_continuum.wl > /tmp/sl2-smooth-wolfram.txt
```

Compare the first four lines of each output with the corresponding archived files in `results/`. Both programs should give a reflected expectation close to `-0.007595991406`. The other three lines use a conditional constant mode and should agree subject to displayed precision. The remaining Rust rows are the figure data. To rebuild the figure and both PDFs, run the following commands from the same SL2 directory with TeX Live, including PGFPlots and the Markdown package.

```sh
build_dir="$(mktemp -d /tmp/sl2-smooth-tex.XXXXXX)"
cp sl2_smooth_coframe_continuum*.tex "$build_dir/"
sed -n '/^second_time,/,$p' /tmp/sl2-smooth-rust.txt > "$build_dir/sl2_smooth_coframe_continuum_figure.csv"
cd "$build_dir"
pdflatex -halt-on-error sl2_smooth_coframe_continuum_figure.tex
pdflatex -halt-on-error -shell-escape sl2_smooth_coframe_continuum.tex
pdflatex -halt-on-error -shell-escape sl2_smooth_coframe_continuum_provenance.tex
```

The build and replay use the two independent programs recorded in the accompanying provenance dated 11 December 2026.
