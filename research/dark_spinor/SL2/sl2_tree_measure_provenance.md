# Provenance of the finite-graph SL2 tree measure

<!-- CLAIMS: C-001 -->
The lattice phase and invariant timelike-normal damping follow the earlier Lorentz lattice action. This calculation rewrites the finite-graph measure by fixing a spanning tree and the remaining root boost. The two-face conditional example prescribes the tree-fixed coframes and uses the sum of the corresponding one-face timelike actions (DS-G97f, DS-G97h, DS-G97k).

<!-- CLAIMS: C-002 -->
On 11 December 2026 Rust checked tree-path multiplication, damping invariance and the boundary product on a two-face graph using noncommuting boosts. The installed Wolfram kernel checked the same identities on independently chosen exact rational link matrices. Rust used the integral representation of the order-zero Bessel difference for the partition factor. Wolfram evaluated the Bessel functions directly. Rust also reproduced the original standard outputs of both crates and the normalized one-face output (DS-G97k).

## Compile and replay

<!-- CLAIMS: C-003 -->
Run from the SL2 directory. Both crates use stable Cargo, have committed lockfiles, and build offline. The script retains temporary output before comparing it with the archived checks.

<!-- CLAIMS: C-004 -->
~~~sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2 || exit
work=$(mktemp -d) || exit
(
  set -e
  for package in sl2_lattice sl2_single_plaquette; do
    manifest="code/rust/$package/Cargo.toml"
    cargo build --manifest-path "$manifest" --release --locked --offline
    cargo run --manifest-path "$manifest" --release --locked --offline \
      > "$work/$package.txt"
    cmp "results/${package}_rust.txt" "$work/$package.txt"
  done
  lattice=code/rust/sl2_lattice/Cargo.toml
  plaquette=code/rust/sl2_single_plaquette/Cargo.toml
  cargo run --manifest-path "$lattice" --release --locked --offline \
    -- --tree > "$work/tree.txt"
  cargo run --manifest-path "$plaquette" --release --locked --offline \
    -- --two-cells > "$work/cells.txt"
  cargo run --manifest-path "$plaquette" --release --locked --offline \
    -- --law > "$work/law.txt"
  cmp results/sl2_tree_rust.txt "$work/tree.txt"
  cmp results/sl2_two_cells_rust.txt "$work/cells.txt"
  cmp results/sl2_plaquette_law_rust.txt "$work/law.txt"
  kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
  "$kernel" -noprompt -script code/wolfram/sl2_tree_measure.wl \
    > "$work/wolfram.txt"
  cmp results/sl2_tree_measure_wolfram.txt "$work/wolfram.txt"
)
~~~

## Rebuild the figure

<!-- CLAIMS: C-005 -->
Use the same terminal after the checks. The plot shows the two-face integral divided by the squared logarithm of inverse damping, with the analytic limiting coefficient (DS-G97k).

<!-- CLAIMS: C-006 -->
~~~sh
(
  set -e
  test -s "$work/cells.txt"
  figures="$PWD/figures"
  cp "$figures/sl2_tree_measure.tex" "$work/"
  cd "$work"
  sed '1s/^DS-G97k //' cells.txt > sl2_two_cells.csv
  cmp "$figures/sl2_two_cells.csv" sl2_two_cells.csv
  pdflatex -interaction=nonstopmode -halt-on-error sl2_tree_measure.tex
  pdftoppm -png -r 150 -singlefile sl2_tree_measure.pdf sl2_tree_measure
)
~~~
