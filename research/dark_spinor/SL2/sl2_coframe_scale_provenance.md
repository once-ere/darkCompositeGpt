# Provenance of the two-face coframe-scale integration

<!-- CLAIMS: C-001 -->
The tree graph, timelike face phase, and damping are inherited from the two-face fixed-coframe calculation. This calculation introduces a shared conformal scale with the explicitly prescribed power weight on the unit interval. It integrates the scale conditionally and sets the cosmological term to zero and omits the matter action. It deliberately admits arbitrarily small scales to examine dependence on the integration domain (DS-G97f, DS-G97h, DS-G97k, DS-G97l).

<!-- CLAIMS: C-002 -->
On 11 December 2026 Rust reused the stable positive representation of the order-zero Bessel difference, with midpoint quadrature in rapidity and in the negative logarithm of the coframe scale. The cutoff in the latter variable stops eight units past $\log(1/\epsilon)/2$. The bound $I_\epsilon(c)\leq\epsilon^{-2}$ gives an omitted tail of at most $e^{-5\epsilon-8(\alpha+1)}\epsilon^{(\alpha-7)/2}$. For the sampled power-divergent case $\alpha=5$, this bounds the error in the rescaled result by $e^{-48}$. Wolfram evaluated the Bessel functions directly at high precision with adaptive integration, splitting at the scale where the face coefficient equals damping. It verified the coframe scaling and the derivative identity used for the limiting bound (DS-G97l).

## Compile and replay

<!-- CLAIMS: C-003 -->
Start in the SL2 directory. Use stable Rust and Cargo in offline mode. The Wolfram command uses the installed application. The default, normalized one-face, and two-face replay commands check the earlier modes of the same Rust crate.

<!-- CLAIMS: C-004 -->
~~~sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2 || exit
work=$(mktemp -d) || exit
(
  set -e
  manifest=code/rust/sl2_single_plaquette/Cargo.toml
  cargo build --manifest-path "$manifest" --release --locked --offline
  cargo run --manifest-path "$manifest" --release --locked --offline \
    > "$work/default.txt"
  cargo run --manifest-path "$manifest" --release --locked --offline \
    -- --law > "$work/law.txt"
  cargo run --manifest-path "$manifest" --release --locked --offline \
    -- --two-cells > "$work/cells.txt"
  cargo run --manifest-path "$manifest" --release --locked --offline \
    -- --coframe-scale > "$work/rust.txt"
  cmp results/sl2_single_plaquette_rust.txt "$work/default.txt"
  cmp results/sl2_plaquette_law_rust.txt "$work/law.txt"
  cmp results/sl2_two_cells_rust.txt "$work/cells.txt"
  cmp results/sl2_coframe_scale_rust.txt "$work/rust.txt"
  kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
  "$kernel" -noprompt -script code/wolfram/sl2_coframe_scale.wl \
    > "$work/wolfram.txt"
  cmp results/sl2_coframe_scale_wolfram.txt "$work/wolfram.txt"
)
~~~

## Rebuild the figure

<!-- CLAIMS: C-005 -->
Use the same terminal to build the plot. The ratios in the figure divide the three rescaled results by their corresponding leading coefficients (DS-G97l).

<!-- CLAIMS: C-006 -->
~~~sh
(
  set -e
  test -s "$work/rust.txt"
  figures="$PWD/figures"
  cp "$figures/sl2_coframe_scale.tex" "$work/"
  cd "$work"
  sed '1s/^DS-G97l //' rust.txt | awk -F, '
    NR==1 {print;next} {n[$2]++; rows[$2,n[$2]]=$0}
    END{for(a=5;a<=9;a+=2) for(i=1;i<=n[a];i++) print rows[a,i]}
  ' > sl2_coframe_scale.csv
  cmp "$figures/sl2_coframe_scale.csv" sl2_coframe_scale.csv
  pdflatex -interaction=nonstopmode -halt-on-error sl2_coframe_scale.tex
  pdftoppm -png -r 150 -singlefile sl2_coframe_scale.pdf sl2_coframe_scale
)
~~~
