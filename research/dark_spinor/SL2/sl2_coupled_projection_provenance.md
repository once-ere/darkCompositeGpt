# Provenance of the self-consistent SL2.2 fixed-transfer projection

<!-- CLAIMS: C-001 -->
The projection uses a constant gap in a fixed radial pairing shell and representative transfers for the two gauge channels. The paired density and current loops come from the linearized neutral quadratic block. The Gaussian transverse sector has a prescribed auxiliary covariance with the previous frequency profile and a Maxwell inverse propagator appropriate to this benchmark. The gap equation uses these screened exchanges, updated at every candidate gap (DS-B80, DS-B93, DS-B94).

<!-- CLAIMS: C-002 -->
On 11 December 2026 Rust reused the closed screening function, verified the global interval and logarithmic derivative bounds, and bisected the gap residual to find its unique positive root. Wolfram used adaptive angular integration, independently inverted the Gaussian matrix, and solved for the zero of the same scalar residual. The normal-response control replaces the polarizations with their zero-gap limits while solving the gap equation (DS-B94).

## Compile and replay

<!-- CLAIMS: C-003 -->
Run from the SL2 directory. Keep the neighboring normal-response crate in place for the offline Cargo dependency. Use the installed Wolfram application kernel for the independent calculation.

<!-- CLAIMS: C-004 -->
~~~sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2 || exit
work=$(mktemp -d) || exit
(
  set -e
  manifest=code/rust/sl2_coupled_projection/Cargo.toml
  cargo build --manifest-path "$manifest" --release --locked --offline
  cargo run --manifest-path "$manifest" --release --locked --offline \
    > "$work/rust.txt"
  cmp results/sl2_coupled_projection_rust.txt "$work/rust.txt"
  kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
  "$kernel" -noprompt -script code/wolfram/sl2_coupled_projection.wl \
    > "$work/wolfram.txt"
  cmp results/sl2_coupled_projection_wolfram.txt "$work/wolfram.txt"
)
~~~

## Rebuild the figure

<!-- CLAIMS: C-005 -->
Use the same terminal after the calculation. The two panels use the trial-gap residual and transverse vertex factor from the Rust sweep (DS-B94).

<!-- CLAIMS: C-006 -->
~~~sh
(
  set -e
  test -s "$work/rust.txt"
  figures="$PWD/figures"
  cp "$figures/sl2_coupled_projection.tex" "$work/"
  cd "$work"
  awk 'BEGIN{print "gap,residual,vertex,K_T"}
    /^[0-9]/' rust.txt > sl2_coupled_projection.csv
  cmp "$figures/sl2_coupled_projection.csv" sl2_coupled_projection.csv
  pdflatex -interaction=nonstopmode -halt-on-error sl2_coupled_projection.tex
  pdftoppm -png -r 150 -singlefile sl2_coupled_projection.pdf \
    sl2_coupled_projection
)
~~~
