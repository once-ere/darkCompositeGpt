# Provenance of the SL2.2 neutral paired response

<!-- CLAIMS: C-001 -->
The calculation uses a constant real gap in a quadratic two-component Nambu block, with opposite residual charges on the two paired constituents. The normal dispersion is linearized at the Fermi surface. Integrations retain all radial energies in that model. The uniform transverse response includes the diamagnetic coefficient matched to the parabolic normal gas (DS-B91).

<!-- CLAIMS: C-002 -->
On 11 December 2026 Rust evaluated the two-band density trace using a rationalized overlap and mapped the unbounded energy integration to a finite interval. The small-momentum coefficient and uniform current response use independent compact integrals. Wolfram verified the Nambu Ward identity and the density and current overlap by exact matrices, then evaluated the finite and limiting responses by adaptive quadrature (DS-B91).

## Compile and replay

<!-- CLAIMS: C-003 -->
Start in the SL2 directory. Cargo uses the dependency-free normal-response crate. The Wolfram command invokes the installed application kernel.

<!-- CLAIMS: C-004 -->
~~~sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2 || exit
work=$(mktemp -d) || exit
(
  set -e
  manifest=code/rust/sl2_normal_response/Cargo.toml
  cargo build --manifest-path "$manifest" --release --locked --offline
  cargo run --manifest-path "$manifest" --release --locked --offline \
    -- --paired-neutral > "$work/rust.txt"
  cmp results/sl2_paired_neutral_response_rust.txt "$work/rust.txt"
  kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
  "$kernel" -noprompt -script code/wolfram/sl2_paired_neutral_response.wl \
    > "$work/wolfram.txt"
  cmp results/sl2_paired_neutral_response_wolfram.txt "$work/wolfram.txt"
)
~~~

## Rebuild the figure

<!-- CLAIMS: C-005 -->
Use the same terminal after the calculation. Plot the limiting density coefficient and the normalized transverse response over the sampled frequencies (DS-B91).

<!-- CLAIMS: C-006 -->
~~~sh
(
  set -e
  test -s "$work/rust.txt"
  figures="$PWD/figures"
  cp "$figures/sl2_paired_neutral_response.tex" "$work/"
  cd "$work"
  awk -F, 'BEGIN{print "alpha,w,density_divided_by_w_squared,small_w_limit,transverse_fraction"}
    $2=="0.01"' rust.txt > sl2_paired_neutral_response.csv
  cmp "$figures/sl2_paired_neutral_response.csv" sl2_paired_neutral_response.csv
  pdflatex -interaction=nonstopmode -halt-on-error sl2_paired_neutral_response.tex
  pdftoppm -png -r 150 -singlefile sl2_paired_neutral_response.pdf \
    sl2_paired_neutral_response
)
~~~
