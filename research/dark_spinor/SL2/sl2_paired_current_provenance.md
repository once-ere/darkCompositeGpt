# Provenance of the finite-momentum SL2.2 paired current response

<!-- CLAIMS: C-001 -->
The calculation extends the quadratic neutral paired model to nonzero momentum transfer, with a prescribed real gap and a normal-band diamagnetic coefficient. The finite transfer enters through shifts of the linearized fermion energy. The analytic difference quotient handles static cancellation before numerical integration. The longitudinal response is evaluated directly from the current insertion and checked against the independent density insertion (DS-B91, DS-B92).

<!-- CLAIMS: C-002 -->
On 11 December 2026 Rust used midpoint quadrature over an angle and a tangent-mapped radial energy. It checked both the finite-shift static integral and the interband identity. Wolfram verified the two symbolic identities and the static primitive, used a Gauss-Legendre angular rule, and integrated the radial energy adaptively after a hyperbolic sine substitution. Both printed the normalized response and the check from density (DS-B92).

## Compile and replay

<!-- CLAIMS: C-003 -->
Start in the SL2 directory. Cargo builds the dependency-free crate with its lockfile. The Wolfram replay invokes the installed application kernel.

<!-- CLAIMS: C-004 -->
~~~sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2 || exit
work=$(mktemp -d) || exit
(
  set -e
  manifest=code/rust/sl2_normal_response/Cargo.toml
  cargo build --manifest-path "$manifest" --release --locked --offline
  cargo run --manifest-path "$manifest" --release --locked --offline \
    -- --paired-neutral > "$work/previous.txt"
  cmp results/sl2_paired_neutral_response_rust.txt "$work/previous.txt"
  cargo run --manifest-path "$manifest" --release --locked --offline \
    -- --paired-current > "$work/rust.txt"
  cmp results/sl2_paired_current_rust.txt "$work/rust.txt"
  kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
  "$kernel" -noprompt -script code/wolfram/sl2_paired_current.wl \
    > "$work/wolfram.txt"
  cmp results/sl2_paired_current_wolfram.txt "$work/wolfram.txt"
)
~~~

## Rebuild the figure

<!-- CLAIMS: C-005 -->
Use the same terminal. The figure shows the two current polarizations and the density-based longitudinal check, all normalized by the diamagnetic scale (DS-B92).

<!-- CLAIMS: C-006 -->
~~~sh
(
  set -e
  test -s "$work/rust.txt"
  figures="$PWD/figures"
  cp "$figures/sl2_paired_current.tex" "$work/"
  cd "$work"
  awk -F, 'BEGIN{print "w,alpha,K_T_over_K_dia,K_L_over_K_dia,K_L_from_density"}
    $2=="1.0"' rust.txt > sl2_paired_current.csv
  cmp "$figures/sl2_paired_current.csv" sl2_paired_current.csv
  pdflatex -interaction=nonstopmode -halt-on-error sl2_paired_current.tex
  pdftoppm -png -r 150 -singlefile sl2_paired_current.pdf sl2_paired_current
)
~~~
