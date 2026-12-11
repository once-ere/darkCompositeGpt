# Provenance of the closed SL2.2 paired screening functions

<!-- CLAIMS: C-001 -->
The model is a fixed-gap quadratic Nambu block for a neutral pair of oppositely charged components. The Euclidean calculation compares the zero-transfer-subtracted frequency and energy loop with the direct two-band spectral representation. The real-frequency continuation uses the positive Euclidean density-sign convention and evaluates the imaginary part above the pair-breaking threshold (DS-B91, DS-B92, DS-B93).

<!-- CLAIMS: C-002 -->
On 11 December 2026 Rust computed the closed Feynman-parameter function, compared density and current against direct two-band quadrature, and integrated the transformed absorption formula. Wolfram verified the shifted polynomial numerator and compared the closed function with the parameter integral. It also checked the absorption slope and used independent high-precision integration after the angular substitution (DS-B93).

## Compile and replay

<!-- CLAIMS: C-003 -->
Start in the SL2 directory. Use stable Rust and Cargo with the committed lockfile, and the installed Wolfram application kernel.

<!-- CLAIMS: C-004 -->
~~~sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2 || exit
work=$(mktemp -d) || exit
(
  set -e
  manifest=code/rust/sl2_normal_response/Cargo.toml
  cargo build --manifest-path "$manifest" --release --locked --offline
  cargo run --manifest-path "$manifest" --release --locked --offline \
    -- --paired-form > "$work/rust.txt"
  cmp results/sl2_paired_form_rust.txt "$work/rust.txt"
  kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
  "$kernel" -noprompt -script code/wolfram/sl2_paired_form.wl \
    > "$work/wolfram.txt"
  cmp results/sl2_paired_form_wolfram.txt "$work/wolfram.txt"
)
~~~

## Rebuild the figure

<!-- CLAIMS: C-005 -->
Use the same terminal. The figure uses the second Rust table, which reports the imaginary part of the continued density in units of the normal-state scale (DS-B93).

<!-- CLAIMS: C-006 -->
~~~sh
(
  set -e
  test -s "$work/rust.txt"
  figures="$PWD/figures"
  cp "$figures/sl2_paired_form.tex" "$work/"
  cd "$work"
  awk 'BEGIN{print "z,spectrum_w_0_5,spectrum_w_1,spectrum_w_2"}
    /^DS-B93/{m++} m==2&&/^[0-9]/' rust.txt > sl2_paired_spectrum.csv
  cmp "$figures/sl2_paired_spectrum.csv" sl2_paired_spectrum.csv
  pdflatex -interaction=nonstopmode -halt-on-error sl2_paired_form.tex
  pdftoppm -png -r 150 -singlefile sl2_paired_form.pdf sl2_paired_form
)
~~~
