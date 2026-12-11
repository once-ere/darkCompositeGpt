# Provenance of the normalized one-plaquette rapidity calculation

<!-- CLAIMS: C-001 -->
The underlying boundary problem and angular average are inherited from the one-link study. Only the conditional rapidity law after angular integration is normalized. In the fixed action path the lattice spacing is constant. In the joint path the lattice spacing varies with the common damping with the ratio $b=\gamma/\epsilon=a^2/(2\kappa\epsilon)$ held fixed (DS-G97h, DS-G97j).

<!-- CLAIMS: C-002 -->
On 11 December 2026 the Rust executable evaluated the positive Bessel difference by midpoint quadrature in rapidity and the fixed-action cumulative probabilities by midpoint quadrature in the hyperbolic sine of rapidity. The Wolfram kernel used its order-zero Bessel function, adaptive quadrature between zeros of the oscillatory factor, and a symbolic comparison of the Laplace transform with the derivative of the limiting joint normalization. Both integrated the joint densities in the rescaled coordinate. The 24 common probability rows agree to within $2\times10^{-9}$ in absolute probability. The Rust executable retained its previous standard output when invoked without options (DS-G97h, DS-G97j).

## Replay Rust and Wolfram

<!-- CLAIMS: C-003 -->
Start in the SL2 directory. The Rust crate has no dependencies. The terminal commands build it with stable Cargo, run the archived numerical mode, run the installed Wolfram application, compare the output with the retained runs, and compare the languages with Python 3.

<!-- CLAIMS: C-004 -->
~~~sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2 || exit
work=$(mktemp -d) || exit
(
  set -e
  manifest=code/rust/sl2_single_plaquette/Cargo.toml
  cargo build --manifest-path "$manifest" --release --locked --offline
  cargo run --manifest-path "$manifest" --release --locked --offline \
    > "$work/default.txt"
  cargo run --manifest-path "$manifest" --release --locked --offline \
    -- --law > "$work/rust.txt"
  cmp results/sl2_single_plaquette_rust.txt "$work/default.txt"
  kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
  "$kernel" -noprompt -script code/wolfram/sl2_plaquette_law.wl \
    > "$work/wolfram.txt"
  cmp results/sl2_plaquette_law_rust.txt "$work/rust.txt"
  cmp results/sl2_plaquette_law_wolfram.txt "$work/wolfram.txt"
  python3 code/python/sl2_plaquette_law_compare.py \
    "$work/rust.txt" "$work/wolfram.txt"
)
~~~

## Replay the figure

<!-- CLAIMS: C-005 -->
Run this block in the same terminal after the replay above. The figure uses the fixed-action table and the joint-action rows at damping $10^{-2}$. Its hollow markers are the limiting cumulative probabilities evaluated at the same horizontal coordinates (DS-G97j).

<!-- CLAIMS: C-006 -->
~~~sh
(
  set -e
  test -s "$work/rust.txt"
  figures="$PWD/figures"
  cp "$figures/sl2_plaquette_law.tex" "$work/"
  cd "$work"
  awk 'BEGIN {print "epsilon,fraction,cdf,limit"}
    /^DS-G97j/{mode++} mode==1 && /^[0-9]/' rust.txt > sl2_law_fixed.csv
  awk 'BEGIN {print "epsilon,b,y,cdf,limit"}
    /^DS-G97j/{mode++} mode==2 && /^1e-2,/' rust.txt > sl2_law_joint.csv
  cmp "$figures/sl2_law_fixed.csv" sl2_law_fixed.csv
  cmp "$figures/sl2_law_joint.csv" sl2_law_joint.csv
  pdflatex -interaction=nonstopmode -halt-on-error sl2_plaquette_law.tex
  pdftoppm -png -r 150 -singlefile sl2_plaquette_law.pdf sl2_plaquette_law
)
~~~
