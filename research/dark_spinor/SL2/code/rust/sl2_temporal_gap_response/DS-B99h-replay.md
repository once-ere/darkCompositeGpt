# Replay DS-B99h

Run these commands in Terminal. The Rust program prints the analytic
bounds as a function of the gap amplitude, and the Wolfram script
independently calculates the same endpoint bounds using analytic
Gaussian integrals. Both were executed on 11 December 2026. The
derivation and its hypotheses are in sl2_screened_bounds.md.

~~~sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
export CARGO_TARGET_DIR="$(mktemp -d /tmp/sl2-bounds-target.XXXXXX)"
build="$(mktemp -d /tmp/sl2-bounds-output.XXXXXX)"
cargo run --release --offline --locked --manifest-path code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_screened_bounds > "$build/sl2_screened_bounds_rust.csv"
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script code/wolfram/sl2_screened_bounds.wl > "$build/sl2_screened_bounds_wolfram.txt"
tail -1 "$build/sl2_screened_bounds_rust.csv"
cat "$build/sl2_screened_bounds_wolfram.txt"
~~~

Compare the final Rust row with the Wolfram output. After the amplitude
column in Rust, the two error bounds are followed by lower bounds on
the density inverse, the auxiliary inverse factor, and the transverse
inverse. To rebuild the figure and PDFs, use TeX Live with PGFPlots and
the Markdown package. Keep the build variable from the preceding step.

~~~sh
cp sl2_screened_bounds*.tex "$build/"
cd "$build"
pdflatex -halt-on-error sl2_screened_bounds_figure.tex
pdflatex -halt-on-error -shell-escape sl2_screened_bounds.tex
pdflatex -halt-on-error -shell-escape sl2_screened_bounds_provenance.tex
~~~
