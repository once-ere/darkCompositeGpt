# Provenance of the one-link Lorentz plaquette integral

<!-- CLAIMS: C-001 -->
The calculation fixes the coordinate coframe to the identity and freezes three link transporters on the oriented time-space face. The fourth link is integrated with angular Haar measures of mass one and radial density exactly $\sinh^2r\,dr$. No matter, coframe or further link integral enters. The scale in the phase is $\gamma=a^2/(2\kappa)$, with lattice spacing $a$ and positive gravitational coupling $\kappa$. The damping is $e^{-\epsilon\cosh r}$ for positive $\epsilon$ and real nonnegative boost rapidity $r$ (DS-G97b, DS-G97d, DS-G97f, DS-G97h).

<!-- CLAIMS: C-002 -->
Rust evaluates the angularly averaged oscillatory integral by midpoint quadrature with a rapidly damped large-rapidity endpoint. It also integrates the difference of the positive Bessel representations in one stable expression. Wolfram checks the Lorentz matrix entry and the exact rotation average, evaluates the Bessel expression at high precision, and independently integrates in the variable $t=\sinh r$ at coupling $0.7$ and damping $0.5$. The two implementations retain the fixed-coefficient finite part and the joint-scaling samples. Rust prints all sampled damping values used in the figure (DS-G97h).

<!-- CLAIMS: C-003 -->
On 11 December 2026 the source and retained outputs were run from the laptop workspace using the locked offline Rust package and the installed Wolfram application. The one-link Rust and Wolfram rows in the SL2 replay evidence table record the matching archived and replayed digests. Start in the SL2 directory to repeat the result (DS-G97h).

<!-- CLAIMS: C-004 -->
```sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2 || exit
work=$(mktemp -d) || exit
(
  set -e
  manifest=code/rust/sl2_single_plaquette/Cargo.toml
  cargo build --manifest-path "$manifest" --release --locked --offline
  cargo run --manifest-path "$manifest" --release --locked --offline \
    > "$work/rust.txt"
  kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
  "$kernel" -noprompt -script code/wolfram/sl2_single_plaquette.wl \
    > "$work/wolfram.txt"
  cmp results/sl2_single_plaquette_rust.txt "$work/rust.txt"
  cmp results/sl2_single_plaquette_wolfram.txt "$work/wolfram.txt"
)
```

## Reproduce the plotted values

<!-- CLAIMS: C-005 -->
After running the calculation above, extract the two labeled Rust tables into the plot working directory. The first figure panel subtracts the fixed logarithm. The second shows the limiting separation as the coefficient-to-damping ratio is varied (DS-G97h).

<!-- CLAIMS: C-006 -->
```sh
(
  set -e
  : "${work:?Run the numerical setup above first}"
  test -s "$work/rust.txt"
  figure_archive="$PWD/figures"
  cp figures/sl2_plaquette_limits.tex "$work/"
  cd "$work"
  awk '/^epsilon,log_subtracted/{on=1} /^epsilon,coefficient_over/{on=0} on' \
    rust.txt > sl2_plaquette_fixed.csv
  awk '/^epsilon,coefficient_over/{on=1} on' \
    rust.txt > sl2_plaquette_joint.csv
  cmp sl2_plaquette_fixed.csv "$figure_archive/sl2_plaquette_fixed.csv"
  cmp sl2_plaquette_joint.csv "$figure_archive/sl2_plaquette_joint.csv"
  pdflatex -interaction=nonstopmode -halt-on-error sl2_plaquette_limits.tex
  pdftoppm -png -r 150 -singlefile sl2_plaquette_limits.pdf sl2_plaquette_limits
)
```
