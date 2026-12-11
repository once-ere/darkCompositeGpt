# Provenance of the three-link SL2 damping calculation

<!-- CLAIMS: C-001 -->
The calculation uses three fine Lorentz transporters, multiplies them to the coarse transporter, and evaluates the fine action on that product. The two inserted coframes enter with normalized bounded metric integration and no additional action term. The normalization divides out the absolute Haar integrals of fine links two and three. The comparison is made at fixed coarse rapidity along the prescribed product-scale damping paths (DS-G97m, DS-G97n, DS-G97o).

<!-- CLAIMS: C-002 -->
On 11 December 2026 Rust integrated the finite-regulator probability laws by midpoint quadrature in the two scaled radial coordinates and the relative direction. The last angular integral was evaluated analytically using the stable difference of exponentials. The limiting calculation integrates the rational angular average and the remaining gamma density. Wolfram verified the exponential density from the first radial and angular variables, used adaptive quadrature for the limiting radial integral, and compared the finite-regulator result at zero coarse rapidity independently (DS-G97o).

## Compile and replay

<!-- CLAIMS: C-003 -->
Use the SL2 directory and stable Cargo in offline mode. Invoke the installed Wolfram kernel for the independent run.

<!-- CLAIMS: C-004 -->
~~~sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2 || exit
work=$(mktemp -d) || exit
(
  set -e
  manifest=code/rust/sl2_foundation/Cargo.toml
  cargo build --manifest-path "$manifest" --release --locked --offline
  cargo run --manifest-path "$manifest" --release --locked --offline \
    -- --three-links > "$work/rust.txt"
  cmp results/sl2_three_link_damping_rust.txt "$work/rust.txt"
  kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
  "$kernel" -noprompt -script code/wolfram/sl2_three_link_damping.wl \
    > "$work/wolfram.txt"
  cmp results/sl2_three_link_damping_wolfram.txt "$work/wolfram.txt"
)
~~~

## Rebuild the figure

<!-- CLAIMS: C-005 -->
Use the same terminal after the replay. The plot uses the product ratio $1/2$ and the two finite-regulator columns alongside the limiting shape (DS-G97o).

<!-- CLAIMS: C-006 -->
~~~sh
(
  set -e
  test -s "$work/rust.txt"
  figures="$PWD/figures"
  cp "$figures/sl2_three_link_damping.tex" "$work/"
  cd "$work"
  awk 'BEGIN{print "rapidity,critical_limit,finite_0_1,finite_0_001"}
    /^[0-9]/' rust.txt > sl2_three_link_damping.csv
  cmp "$figures/sl2_three_link_damping.csv" sl2_three_link_damping.csv
  pdflatex -interaction=nonstopmode -halt-on-error sl2_three_link_damping.tex
  pdftoppm -png -r 150 -singlefile sl2_three_link_damping.pdf \
    sl2_three_link_damping
)
~~~
