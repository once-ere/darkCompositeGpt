# Provenance of the all-frequency SL2.2 pairing bound

<!-- CLAIMS: C-001 -->
The benchmark is the two-component linear pairing map of the normal gas, on a fixed flat background. The prescribed normal-state polarization of the density exchange is nonnegative. Its momentum and frequency dependence is retained within a bound by the static unscreened Coulomb exchange. The massive exchange is bounded by the same potential. The momentum and Matsubara cutoffs are removed in a norm defined by the square-integrable kernel. The result uses no assumption about an independently fitted short-range pairing interaction (DS-B83, DS-B84, DS-B85, DS-B88, DS-B89).

<!-- CLAIMS: C-002 -->
On 11 December 2026 Rust evaluated the analytic norm bound, solved for its crossing of one, and used midpoint quadrature after a quadratic change of variable to check the logarithmic core. Wolfram independently checked the charge eigenvalues and thermal hyperbolic-function identity, used adaptive high-precision quadrature for the core, and found the crossing by a root solver. The threshold is a sufficient condition from the bound. It does not give an onset temperature (DS-B89).

## Compile and replay

<!-- CLAIMS: C-003 -->
Start in the SL2 directory. The two Cargo crates must remain neighbors so the offline path dependency resolves. The default static output is checked before comparing the new mode with the installed Wolfram calculation.

<!-- CLAIMS: C-004 -->
~~~sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2 || exit
work=$(mktemp -d) || exit
(
  set -e
  manifest=code/rust/sl2_screened_gap/Cargo.toml
  cargo build --manifest-path "$manifest" --release --locked --offline
  cargo run --manifest-path "$manifest" --release --locked --offline \
    > "$work/default.txt"
  cargo run --manifest-path "$manifest" --release --locked --offline \
    -- --retarded-bound > "$work/rust.txt"
  cmp results/sl2_screened_gap_rust.txt "$work/default.txt"
  cmp results/sl2_retarded_bound_rust.txt "$work/rust.txt"
  kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
  "$kernel" -noprompt -script code/wolfram/sl2_retarded_bound.wl \
    > "$work/wolfram.txt"
  cmp results/sl2_retarded_bound_wolfram.txt "$work/wolfram.txt"
)
~~~

## Rebuild the figure

<!-- CLAIMS: C-005 -->
Use the same terminal after the replay. The temperature plot compares the analytic norm bound with one, the eigenvalue required by the linearized gap equation (DS-B89).

<!-- CLAIMS: C-006 -->
~~~sh
(
  set -e
  test -s "$work/rust.txt"
  figures="$PWD/figures"
  cp "$figures/sl2_retarded_bound.tex" "$work/"
  cd "$work"
  awk 'BEGIN{print "temperature,closed_norm_bound,integrated_envelope_bound"}
    /^[0-9]/' rust.txt > sl2_retarded_bound.csv
  cmp "$figures/sl2_retarded_bound.csv" sl2_retarded_bound.csv
  pdflatex -interaction=nonstopmode -halt-on-error sl2_retarded_bound.tex
  pdftoppm -png -r 150 -singlefile sl2_retarded_bound.pdf sl2_retarded_bound
)
~~~
