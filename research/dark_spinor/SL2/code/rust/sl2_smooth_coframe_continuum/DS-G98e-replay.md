# Replay DS-G98e

The programs calculate the variance of the regularized Gaussian field at
one point. Both sum all temporal modes analytically and retain spatial
modes inside the sphere of radius 4N for the finite-N examples. These
calculations were executed on 11 December 2026. The volume limits and
the tail bound are derived in sl2_isotropic_volume.md.

~~~sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2
export CARGO_TARGET_DIR="$(mktemp -d /tmp/sl2-isotropic-target.XXXXXX)"
build="$(mktemp -d /tmp/sl2-isotropic-output.XXXXXX)"
cargo run --locked --offline --release --manifest-path code/rust/sl2_smooth_coframe_continuum/Cargo.toml --bin sl2_isotropic_volume > "$build/sl2_isotropic_volume_rust.csv"
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script code/wolfram/sl2_isotropic_volume.wl > "$build/sl2_isotropic_volume_wolfram.txt"
cat "$build/sl2_isotropic_volume_rust.csv" "$build/sl2_isotropic_volume_wolfram.txt"
~~~

Compare the first four Rust data rows with the four Wolfram triples.
The scaled variance coefficient computed by the independent radial
integrations should be about 0.014793938380. With TeX Live, PGFPlots
and the Markdown package, build the figures and PDFs as follows.

~~~sh
cp sl2_isotropic_volume*.tex "$build/"
cd "$build"
pdflatex -halt-on-error sl2_isotropic_volume_figure.tex
pdflatex -halt-on-error -shell-escape sl2_isotropic_volume.tex
pdflatex -halt-on-error -shell-escape sl2_isotropic_volume_provenance.tex
~~~
