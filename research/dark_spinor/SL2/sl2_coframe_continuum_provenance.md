# Provenance of the conditional SL2 coframe continuum contribution

<!-- CLAIMS: C-001 -->
The refined unit box retains the six incident plaquette phases for each selected even-anchor time link. Every other link is fixed to the identity. The conformal profile family is smooth and uniformly invertible. The joint limit ties the positive damping to the fine spacing. These restrictions define the conditional problem and the action used in the calculation (DS-G97f, DS-G97p, DS-G97q).

<!-- CLAIMS: C-002 -->
On 11 December 2026 Rust integrated the small angular deficit against the positive radial Haar law and accumulated the logarithmic weights over the selected anchors. It also integrated the normalized weight over the prescribed amplitude. Wolfram used direct high-precision Bessel differences for the single-link weight, checked the analytic radial moment and spatial gradient integral, and independently integrated the amplitude. The finite four-dimensional anchor count reduces to a single-coordinate sum with multiplicity $(N-1)^3$ for the sinusoidal test profile (DS-G97q).

## Compile and replay

<!-- CLAIMS: C-003 -->
Start from the SL2 directory. Use stable Cargo with the committed lockfile and the installed Wolfram kernel.

<!-- CLAIMS: C-004 -->
~~~sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2 || exit
work=$(mktemp -d) || exit
(
  set -e
  manifest=code/rust/sl2_single_plaquette/Cargo.toml
  cargo build --manifest-path "$manifest" --release --locked --offline
  cargo run --manifest-path "$manifest" --release --locked --offline \
    -- --coframe-continuum > "$work/rust.txt"
  cmp results/sl2_coframe_continuum_rust.txt "$work/rust.txt"
  kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
  "$kernel" -noprompt -script code/wolfram/sl2_coframe_continuum.wl \
    > "$work/wolfram.txt"
  cmp results/sl2_coframe_continuum_wolfram.txt "$work/wolfram.txt"
)
~~~

## Rebuild the figure

<!-- CLAIMS: C-005 -->
Use the same terminal after the numerical run. The plotted ordinate divides each discrete action by its continuum value at the specified damping ratio (DS-G97q).

<!-- CLAIMS: C-006 -->
~~~sh
(
  set -e
  test -s "$work/rust.txt"
  figures="$PWD/figures"
  cp "$figures/sl2_coframe_continuum.tex" "$work/"
  cd "$work"
  awk 'BEGIN{print "cells_per_coarse_axis,damping_over_h,action,limit,coframe_average,average_limit"}
    /^[0-9]/' rust.txt > sl2_coframe_continuum.csv
  cmp "$figures/sl2_coframe_continuum.csv" sl2_coframe_continuum.csv
  pdflatex -interaction=nonstopmode -halt-on-error sl2_coframe_continuum.tex
  pdftoppm -png -r 150 -singlefile sl2_coframe_continuum.pdf \
    sl2_coframe_continuum
)
~~~
