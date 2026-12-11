# Provenance of the conditional 4D SL2 interior-link integral

<!-- CLAIMS: C-001 -->
Use a block divided by three in four directions, with one internal time link integrated. All other link matrices are fixed to the identity. The incident forward and backward faces retain their curvature terms and conformal coframe weights. The prescribed distribution on the differences of squared scales is uniform in a ball in one, two, or three spatial coefficient directions. The actual coframe columns remain bounded and nondegenerate (DS-G97f, DS-G97h, DS-G97p).

<!-- CLAIMS: C-002 -->
On 11 December 2026 Rust counted the link occurrences in the fine-face incidence lists and integrated the angularly reduced expression by midpoint quadrature after a logarithmic change of coefficient radius. Wolfram independently counted the orientations, checked the determinant and inverse-coframe factor, and evaluated the same average with direct Bessel functions and adaptive integration. The illustrative fixed coefficient radius is $0.35$. The joint path samples use ratios of coefficient radius to damping of $1/2,1,2$ (DS-G97p).

## Compile and replay

<!-- CLAIMS: C-003 -->
Start from the SL2 directory and use stable Cargo. The Rust program is in a standalone, dependency-free Cargo crate. The second implementation runs in the installed Wolfram kernel.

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
  cmp results/sl2_single_plaquette_rust.txt "$work/default.txt"
  cargo run --manifest-path "$manifest" --release --locked --offline \
    -- --four-dimensional-star > "$work/rust.txt"
  cmp results/sl2_4d_star_rust.txt "$work/rust.txt"
  kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
  "$kernel" -noprompt -script code/wolfram/sl2_4d_star.wl \
    > "$work/wolfram.txt"
  cmp results/sl2_4d_star_wolfram.txt "$work/wolfram.txt"
)
~~~

## Rebuild the figure

<!-- CLAIMS: C-005 -->
Continue in the same terminal. The left panel divides each power- or log-rescaled fixed-radius result by its corresponding analytic leading coefficient. The right panel plots the joint limits at the three selected ratios (DS-G97p).

<!-- CLAIMS: C-006 -->
~~~sh
(
  set -e
  test -s "$work/rust.txt"
  figures="$PWD/figures"
  cp "$figures/sl2_4d_star.tex" "$work/"
  cd "$work"
  awk 'BEGIN{print "epsilon,dimension,rescaled_integral,limiting_coefficient"}
    /^DS-G97p/{m++} m==2&&/^[0-9]/' rust.txt > sl2_star_fixed.csv
  awk 'BEGIN{print "radius_over_epsilon,dimension,joint_integral,joint_limit"}
    /^DS-G97p/{m++} m==3&&/^[0-9]/' rust.txt > sl2_star_joint.csv
  cmp "$figures/sl2_star_fixed.csv" sl2_star_fixed.csv
  cmp "$figures/sl2_star_joint.csv" sl2_star_joint.csv
  pdflatex -interaction=nonstopmode -halt-on-error sl2_4d_star.tex
  pdftoppm -png -r 150 -singlefile sl2_4d_star.pdf sl2_4d_star
)
~~~
