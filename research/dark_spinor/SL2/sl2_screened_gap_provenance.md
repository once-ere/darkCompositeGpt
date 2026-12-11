# Provenance of the SL2.2 static screened pairing onset

<!-- CLAIMS: C-001 -->
This calculation uses the compact internal gauge exchange matrix and normal-state polarization previously checked in SL2. The radial pairing equation describes the symmetric total-charge-zero block and uses the prescribed static density-response function. The nonrelativistic dispersion is extended over the unbounded radial integration domain as part of the benchmark. The code performs a linear onset calculation about the unpaired gas (DS-B83, DS-B84, DS-B85).

<!-- CLAIMS: C-002 -->
On 11 December 2026 Rust ran with composite midpoint angular integration, the stable large-transfer response series, and bisection in the logarithm of inverse temperature using maximum-norm-scaled power iteration for the leading eigenvalue. Wolfram used a Gauss–Legendre angular rule with its own radial grid and a secant search. Both retained the computed onset and sample eigenvalues. The normal-state Rust program's original output was also checked byte for byte after sharing its density-response function with the onset crate (DS-B84, DS-B85).

## Compile and reproduce the calculation

<!-- CLAIMS: C-003 -->
Start from the SL2 directory. Stable Rust and Cargo build the new crate from its manifest and local response-library dependency without accessing the network. Use the installed Wolfram application for the second run.

<!-- CLAIMS: C-004 -->
~~~sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2 || exit
work=$(mktemp -d) || exit
(
  set -e
  manifest=code/rust/sl2_screened_gap/Cargo.toml
  cargo build --manifest-path "$manifest" --release --locked --offline
  cargo run --manifest-path "$manifest" --release --locked --offline \
    > "$work/rust.txt"
  kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
  "$kernel" -noprompt -script code/wolfram/sl2_screened_gap.wl \
    > "$work/wolfram.txt"
  cmp results/sl2_screened_gap_rust.txt "$work/rust.txt"
  cmp results/sl2_screened_gap_wolfram.txt "$work/wolfram.txt"
  cargo run --manifest-path code/rust/sl2_normal_response/Cargo.toml \
    --release --locked --offline > "$work/response.txt"
  cmp results/sl2_normal_response_rust.txt "$work/response.txt"
)
~~~

## Reproduce the figure

<!-- CLAIMS: C-005 -->
Use the same terminal after the numerical replay. The first table holds the eigenvalues at the temperatures sampled in Rust. The second compares the infinite-range mapping and finite momentum caps at density-response quadrature and radial mesh scale three. In this table zero reciprocal momentum cap signifies the unbounded interval (DS-B85).

<!-- CLAIMS: C-006 -->
~~~sh
(
  set -e
  test -s "$work/rust.txt"
  figures="$PWD/figures"
  cp "$figures/sl2_screened_gap.tex" "$work/"
  cd "$work"
  awk 'BEGIN{print "z,eigenvalue"} /^DS-B85/{mode++}
    mode==2 && /^[0-9]/' rust.txt > sl2_gap_eigen.csv
  awk -F, 'BEGIN{print "inverse_cap,onset"}
    $1==3 && $2==120 {print ($3 ? 1/$3 : 0) "," $4}' rust.txt \
    > sl2_gap_cap.csv
  cmp "$figures/sl2_gap_eigen.csv" sl2_gap_eigen.csv
  cmp "$figures/sl2_gap_cap.csv" sl2_gap_cap.csv
  pdflatex -interaction=nonstopmode -halt-on-error sl2_screened_gap.tex
  pdftoppm -png -r 150 -singlefile sl2_screened_gap.pdf sl2_screened_gap
)
~~~
