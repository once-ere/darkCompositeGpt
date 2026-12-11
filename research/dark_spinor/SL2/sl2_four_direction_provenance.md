# Provenance of the four-direction SL2 conditional continuum calculation

<!-- CLAIMS: C-001 -->
The box refinement selects four disjoint classes of links, includes their incident fine faces, and retains identity values on other transporters. The coframe is a positive smooth conformal profile. The normalized angular phase is expanded in its second moment along damping proportional to the fine spacing (DS-G97f, DS-G97p, DS-G97q, DS-G97r).

<!-- CLAIMS: C-002 -->
On 11 December 2026 Rust checked the boost and rotation covariance and integrated the radial second moments before summing the quadratic coframe term. Wolfram verified the symbolic angular covariance independently and evaluated the radial second moment in terms of modified Bessel functions. The finite-spacing values are quadratic contributions. The continuum derivation bounds higher terms as the spacing vanishes (DS-G97r).

## Compile and replay

<!-- CLAIMS: C-003 -->
Start in the SL2 directory. Cargo builds the package offline and the independent run uses the installed Wolfram application.

<!-- CLAIMS: C-004 -->
~~~sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2 || exit
work=$(mktemp -d) || exit
(
  set -e
  manifest=code/rust/sl2_single_plaquette/Cargo.toml
  cargo build --manifest-path "$manifest" --release --locked --offline
  cargo run --manifest-path "$manifest" --release --locked --offline \
    -- --four-directions > "$work/rust.txt"
  cmp results/sl2_four_direction_rust.txt "$work/rust.txt"
  kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
  "$kernel" -noprompt -script code/wolfram/sl2_four_direction.wl \
    > "$work/wolfram.txt"
  cmp results/sl2_four_direction_wolfram.txt "$work/wolfram.txt"
)
~~~

## Rebuild the figure

<!-- CLAIMS: C-005 -->
Use the same terminal after the numerical check. Plot the ratio of the temporal to spatial quadratic contributions for conformal modes of the same amplitude (DS-G97r).

<!-- CLAIMS: C-006 -->
~~~sh
(
  set -e
  test -s "$work/rust.txt"
  figures="$PWD/figures"
  cp "$figures/sl2_four_direction.tex" "$work/"
  cd "$work"
  awk 'BEGIN{print "cells,mode,time_quadratic,space_quadratic,time_limit,space_limit"}
    /^DS-G97r/{m++} m==2&&/^[0-9]/' rust.txt > sl2_four_direction.csv
  cmp "$figures/sl2_four_direction.csv" sl2_four_direction.csv
  pdflatex -interaction=nonstopmode -halt-on-error sl2_four_direction.tex
  pdftoppm -png -r 150 -singlefile sl2_four_direction.pdf sl2_four_direction
)
~~~
