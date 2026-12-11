# Provenance of the SL2 link subdivision calculation

<!-- CLAIMS: C-001 -->
The comparison subdivides an edge and evaluates the fine action on the product of its two transporters. The coframe at the inserted vertex is integrated with normalized compact metric weight and has no separate action term. The other coframes and gauge links may fluctuate. The result compares the induced density relative to coarse Haar measure at equal damping and at an explicitly asymmetric choice. The damping-free comparison uses bounded coarse rapidities (DS-G97f, DS-G97m, DS-G97n).

<!-- CLAIMS: C-002 -->
On 11 December 2026 Rust evaluated the product-link convolution using a stable angular average and midpoint integration in hyperbolic rapidity, then checked it against the invariant radial formula. Wolfram verified the Minkowski length symbolically, performed high-precision adaptive quadrature of the angularly integrated density, and evaluated the Bessel function independently. Both checks retain the radial limits and sample the rescaled density along the two regulator paths (DS-G97n).

## Compile and replay

<!-- CLAIMS: C-003 -->
Start in the SL2 directory. Cargo builds the dependency-free package using its lockfile and offline mode. The Wolfram command invokes the installed desktop application kernel.

<!-- CLAIMS: C-004 -->
~~~sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2 || exit
work=$(mktemp -d) || exit
(
  set -e
  manifest=code/rust/sl2_foundation/Cargo.toml
  cargo build --manifest-path "$manifest" --release --locked --offline
  cargo run --manifest-path "$manifest" --release --locked --offline \
    -- --subdivision > "$work/rust.txt"
  cmp results/sl2_link_subdivision_rust.txt "$work/rust.txt"
  kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
  "$kernel" -noprompt -script code/wolfram/sl2_link_subdivision.wl \
    > "$work/wolfram.txt"
  cmp results/sl2_link_subdivision_wolfram.txt "$work/wolfram.txt"
)
~~~

## Rebuild the figure

<!-- CLAIMS: C-005 -->
Use the same terminal after the replay. The solid curves join the numerical samples at total damping $10^{-2}$. The dashed curves give the analytic compact-test limits (DS-G97n).

<!-- CLAIMS: C-006 -->
~~~sh
(
  set -e
  test -s "$work/rust.txt"
  figures="$PWD/figures"
  cp "$figures/sl2_link_subdivision.tex" "$work/"
  cd "$work"
  awk -F, 'BEGIN{print "total_damping,rapidity,symmetric,asymmetric,symmetric_limit,asymmetric_limit"}
    $1=="0.0100"' rust.txt > sl2_link_subdivision.csv
  cmp "$figures/sl2_link_subdivision.csv" sl2_link_subdivision.csv
  pdflatex -interaction=nonstopmode -halt-on-error sl2_link_subdivision.tex
  pdftoppm -png -r 150 -singlefile sl2_link_subdivision.pdf \
    sl2_link_subdivision
)
~~~
