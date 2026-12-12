# Replay DS-G98d

The programs check the two-time covariance and determinant of the
reference oscillator, which are the worked example in the note. They
were executed on 11 December 2026. The proof for the interacting law
is in sl2_reflection_positive_coframe.md.

~~~sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
export CARGO_TARGET_DIR="$(mktemp -d /tmp/sl2-positive-target.XXXXXX)"
build="$(mktemp -d /tmp/sl2-positive-output.XXXXXX)"
cargo run --release --offline --locked --manifest-path code/rust/sl2_smooth_coframe_continuum/Cargo.toml --bin sl2_reflection_positive_coframe > "$build/sl2_reflection_positive_coframe_rust.txt"
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script code/wolfram/sl2_reflection_positive_coframe.wl > "$build/sl2_reflection_positive_coframe_wolfram.txt"
head -1 "$build/sl2_reflection_positive_coframe_rust.txt"
cat "$build/sl2_reflection_positive_coframe_wolfram.txt"
~~~

Both should give the mixed covariance 0.112354490403 and determinant
0.000463617713 to the displayed precision. The Rust output also
includes the sweep used in the figure. With TeX Live, PGFPlots and
the Markdown package, run:

~~~sh
cp sl2_reflection_positive_coframe*.tex "$build/"
sed -n '/^second_time,/,$p' "$build/sl2_reflection_positive_coframe_rust.txt" > "$build/sl2_reflection_positive_coframe_figure.csv"
cd "$build"
pdflatex -halt-on-error sl2_reflection_positive_coframe_figure.tex
pdflatex -halt-on-error -shell-escape sl2_reflection_positive_coframe.tex
pdflatex -halt-on-error -shell-escape sl2_reflection_positive_coframe_provenance.tex
~~~
