# Provenance of the SL2 finite-graph damping limit

<!-- CLAIMS: C-001 -->
The calculation retains the complete link product and integrates the coframes in local time gauge with a compact, nondegenerate metric restriction. The real action supplies a factor of unit absolute value on the quotient by the compact residual rotation group. Compact-test convergence uses the damping bound on a uniform rapidity cap. The obstruction to a finite complex limit uses the full variation norm (DS-G97f, DS-G97k, DS-G97m).

<!-- CLAIMS: C-002 -->
On 11 December 2026 Rust evaluated radial Haar mass with the substitution $y=\epsilon\cosh r$ followed by $y=\epsilon+t^2$. Wolfram evaluated the total through $K_1$ and the capped mass by adaptive quadrature directly in $r$. The example uses seven links and divides out the coframe mass in its probability ratios. Both calculations used the limit density $y e^{-y}$, and Wolfram also verified its cumulative function and the undamped rapidity-cap integral (DS-G97m).

## Compile and replay

<!-- CLAIMS: C-003 -->
Start in the SL2 directory. Cargo builds the dependency-free package offline. The Wolfram command uses the installed application. Compare the default Rust run, the variation calculation, and the Wolfram output with their archives.

<!-- CLAIMS: C-004 -->
~~~sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2 || exit
work=$(mktemp -d) || exit
(
  set -e
  manifest=code/rust/sl2_foundation/Cargo.toml
  cargo build --manifest-path "$manifest" --release --locked --offline
  cargo run --manifest-path "$manifest" --release --locked --offline \
    > "$work/default.txt"
  cargo run --manifest-path "$manifest" --release --locked --offline \
    -- --variation > "$work/rust.txt"
  cmp results/sl2_foundation_rust.txt "$work/default.txt"
  cmp results/sl2_fluctuating_variation_rust.txt "$work/rust.txt"
  kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
  "$kernel" -noprompt -script code/wolfram/sl2_fluctuating_variation.wl \
    > "$work/wolfram.txt"
  cmp results/sl2_fluctuating_variation_wolfram.txt "$work/wolfram.txt"
)
~~~

## Rebuild the figure

<!-- CLAIMS: C-005 -->
Use the same terminal after the numerical replay. The left panel shows the fraction of absolute mass at rapidity at most two on all seven links. The right panel shows the distribution of the largest rescaled link at damping $10^{-1}$ and its limiting distribution (DS-G97m).

<!-- CLAIMS: C-006 -->
~~~sh
(
  set -e
  test -s "$work/rust.txt"
  figures="$PWD/figures"
  cp "$figures/sl2_fluctuating_variation.tex" "$work/"
  cd "$work"
  awk 'BEGIN{print "epsilon,scaled_one_link_variation,scaled_seven_link_variation,compact_fraction"}
    /^DS-G97m/{m++} m==1 && /^[0-9]/' rust.txt > sl2_variation_compact.csv
  awk -F, 'BEGIN{print "scaled_radial_cutoff,epsilon,max_cdf,max_cdf_limit"}
    /^DS-G97m/{m++} m==2 && $2=="1e-1"' rust.txt > sl2_variation_max.csv
  cmp "$figures/sl2_variation_compact.csv" sl2_variation_compact.csv
  cmp "$figures/sl2_variation_max.csv" sl2_variation_max.csv
  pdflatex -interaction=nonstopmode -halt-on-error sl2_fluctuating_variation.tex
  pdftoppm -png -r 150 -singlefile sl2_fluctuating_variation.pdf \
    sl2_fluctuating_variation
)
~~~
