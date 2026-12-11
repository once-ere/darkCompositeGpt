# Provenance of the cutoff-free retarded pairing onset

<!-- CLAIMS: C-001 -->
The calculation uses a linear pairing operator in the unpaired gas of SL2.2, with prescribed longitudinal density screening and bare massive-vector exchange. The trial support is defined in energy relative to the chemical potential and in fermion Matsubara frequency. The operator remains on the full momentum and frequency domain. Its largest eigenvalue is bounded below by a trial Rayleigh quotient and above by a Schur norm estimate (DS-B83, DS-B84, DS-B88, DS-B89, DS-B90).

<!-- CLAIMS: C-002 -->
On 11 December 2026 Rust evaluated the trial matrix eigenvalue, the thermal weight and the frequency-tail bound, and bisected in the logarithm of inverse temperature. Wolfram checked the derivative of the angular response independently, diagonalized the trial matrix, and solved for the root of the trial bound. Both evaluate the upper bound in the same units. The crossing of each bound is a bracket endpoint for the linear model (DS-B90).

## Compile and replay

<!-- CLAIMS: C-003 -->
Run from the SL2 directory. Keep the neighboring normal-response crate in place as required by the offline path dependency. The replay checks the prior static and upper-bound modes along with the new onset calculation.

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
    -- --retarded-bound > "$work/bound.txt"
  cargo run --manifest-path "$manifest" --release --locked --offline \
    -- --retarded-onset > "$work/rust.txt"
  cmp results/sl2_screened_gap_rust.txt "$work/default.txt"
  cmp results/sl2_retarded_bound_rust.txt "$work/bound.txt"
  cmp results/sl2_retarded_onset_rust.txt "$work/rust.txt"
  kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
  "$kernel" -noprompt -script code/wolfram/sl2_retarded_onset.wl \
    > "$work/wolfram.txt"
  cmp results/sl2_retarded_onset_wolfram.txt "$work/wolfram.txt"
)
~~~

## Rebuild the figure

<!-- CLAIMS: C-005 -->
Use the same terminal after the numerical replay. The curves compare the analytic lower and upper bounds with the unit eigenvalue threshold (DS-B90).

<!-- CLAIMS: C-006 -->
~~~sh
(
  set -e
  test -s "$work/rust.txt"
  figures="$PWD/figures"
  cp "$figures/sl2_retarded_onset.tex" "$work/"
  cd "$work"
  awk 'BEGIN{print "z,temperature,lower_bound,upper_bound"}
    /^[0-9]/' rust.txt > sl2_retarded_onset.csv
  cmp "$figures/sl2_retarded_onset.csv" sl2_retarded_onset.csv
  pdflatex -interaction=nonstopmode -halt-on-error sl2_retarded_onset.tex
  pdftoppm -png -r 150 -singlefile sl2_retarded_onset.pdf sl2_retarded_onset
)
~~~
