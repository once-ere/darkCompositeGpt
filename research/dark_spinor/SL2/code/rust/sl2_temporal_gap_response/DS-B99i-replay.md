# Replay DS-B99i

The first two integers after the executable give the orders of the
transfer quadrature and polarization quadrature. The optional last
argument is the strength of the transverse probe map. An omitted
strength is zero, the original DS-B99g calculation. This comparison
was executed on 11 December 2026.

~~~sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
export CARGO_TARGET_DIR="$(mktemp -d /tmp/sl2-transverse-choice-target.XXXXXX)"
build="$(mktemp -d /tmp/sl2-transverse-choice-output.XXXXXX)"
cargo build --offline --locked --release --manifest-path code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_screened_projection
bin="$CARGO_TARGET_DIR/release/sl2_screened_projection"
"$bin" 20 16 > "$build/alpha0.csv"
"$bin" 20 16 0.1 > "$build/alpha1.csv"
"$bin" 24 24 0.1 > "$build/alpha1_refined.csv"
SL2_TRANSVERSE_CHOICE=1 SL2_PROJECTION_SOURCE="$build/alpha1.csv" /Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script code/wolfram/sl2_screened_projection.wl
~~~

Compare the gap amplitude at the final iteration in each CSV, and the
screening and vertex columns at the same transfers. The Wolfram script
checks the pairing-shell integral and redoes the two-field matrix
inversion with the Rust polarization supplied as input. Rust outputs
are archived as sl2_screened_projection_20.rust.csv and
sl2_transverse_choice_{20,24}.rust.csv under results/.

To compute the percentage difference and recreate the figure, use
the previous temporary directory and TeX Live with PGFPlots and the
Markdown package.

~~~sh
# Select the final amplitude from each eight-column iteration table.
d0="$(awk -F, 'NR>1 && NF==8 {d=$4} END{print d}' "$build/alpha0.csv")"
d1="$(awk -F, 'NR>1 && NF==8 {d=$4} END{print d}' "$build/alpha1.csv")"
awk -v before="$d0" -v after="$d1" 'BEGIN{printf "Percent increase: %.4f\n",100*(after/before-1)}'
printf 'strength,amplitude\n0,%s\n0.1,%s\n' "$d0" "$d1" > "$build/sl2_transverse_choice_figure.csv"
cp sl2_transverse_choice*.tex "$build/"
cd "$build"
pdflatex -halt-on-error sl2_transverse_choice_figure.tex
pdflatex -halt-on-error -shell-escape sl2_transverse_choice.tex
pdflatex -halt-on-error -shell-escape sl2_transverse_choice_provenance.tex
~~~
