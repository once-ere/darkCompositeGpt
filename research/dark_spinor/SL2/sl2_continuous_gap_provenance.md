# Provenance of the continuous-transfer SL2.2 scalar gap calculation

<!-- CLAIMS: C-001 -->
The gap is a constant scalar on a finite model pairing shell. Density and transverse current screening are computed at that gap for each transfer from the linearized neutral paired block. This calculation removes the representative-transfer choice from the shell projection. The auxiliary covariance in the transverse sector and the constant angular weight are explicit model inputs (DS-B93, DS-B94, DS-B95).

<!-- CLAIMS: C-002 -->
On 11 December 2026 Rust used nested midpoint integration after mapping energy, frequency, forward transfer, and the narrow angular current response. The implementation uses exact measures of the mapped angular cells. It bisected the gap residual for successive meshes. Wolfram used independent Gaussian integration on the transformed variables and an independent root solve. Both compute screening and conditional transverse vertex feedback at the trial gap. The remaining numerical mesh spread limits the precision of the reported root (DS-B95).

## Compile and replay

<!-- CLAIMS: C-003 -->
Run from the SL2 directory. Keep the neighboring response crate for the offline Cargo dependency. The installed Wolfram application runs the independent quadrature.

<!-- CLAIMS: C-004 -->
~~~sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2 || exit
work=$(mktemp -d) || exit
(
  set -e
  manifest=code/rust/sl2_coupled_projection/Cargo.toml
  cargo build --manifest-path "$manifest" --release --locked --offline
  cargo run --manifest-path "$manifest" --release --locked --offline \
    -- --continuous-transfer > "$work/rust.txt"
  cmp results/sl2_continuous_gap_rust.txt "$work/rust.txt"
  kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
  "$kernel" -noprompt -script code/wolfram/sl2_continuous_gap.wl \
    > "$work/wolfram.txt"
  cmp results/sl2_continuous_gap_wolfram.txt "$work/wolfram.txt"
)
~~~

## Rebuild the figure

<!-- CLAIMS: C-005 -->
Continue in the same terminal. The two panels use the transfer-integrated scalar residual contributions and the mesh-by-mesh root (DS-B95).

<!-- CLAIMS: C-006 -->
~~~sh
(
  set -e
  test -s "$work/rust.txt"
  figures="$PWD/figures"
  cp "$figures/sl2_continuous_gap.tex" "$work/"
  cd "$work"
  awk 'BEGIN{print "mesh,log_gap,gap,longitudinal,transverse,probe_vertex"}
    /^DS-B95/{m++} m==1&&/^[0-9]/' rust.txt > sl2_continuous_mesh.csv
  awk 'BEGIN{print "log_gap,longitudinal,transverse,total"}
    /^DS-B95/{m++} m==2&&/^[0-9]/' rust.txt > sl2_continuous_transfer.csv
  cmp "$figures/sl2_continuous_mesh.csv" sl2_continuous_mesh.csv
  cmp "$figures/sl2_continuous_transfer.csv" sl2_continuous_transfer.csv
  pdflatex -interaction=nonstopmode -halt-on-error sl2_continuous_gap.tex
  pdftoppm -png -r 150 -singlefile sl2_continuous_gap.pdf \
    sl2_continuous_gap
)
~~~
