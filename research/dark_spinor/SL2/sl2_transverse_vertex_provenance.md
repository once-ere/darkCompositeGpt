# Provenance of the SL2.2 transverse vertex calculation

<!-- CLAIMS: C-001 -->
The reference model fixes a flat Euclidean geometry, a unit residual Abelian probe charge, one massive Dirac component, and zero spatial loop momentum. Only the two vertices and two propagators in the displayed current trace enter the numerical integral. The loop frequency runs over the entire real line (DS-B86).

<!-- CLAIMS: C-002 -->
On 11 December 2026 Rust used Euclidean matrices with an off-diagonal time matrix and mapped the frequency line by a tangent. The Wolfram implementation used a diagonal time matrix, exact matrix algebra for the Ward and parity identities and the zero-frequency integrand, and adaptive quadrature of the rational trace difference. Here zero frequency in the analytic comparison is the loop frequency. Each implementation used the Pauli coefficients $1/8$ and $1/4$, with mass $3$ and spatial transfer $0.8$ (DS-B86).

## Compile and replay

<!-- CLAIMS: C-003 -->
Run in the SL2 directory. Cargo compiles the self-contained package offline. The same command block invokes the installed Wolfram application after the Rust run. Both outputs are compared with the archived runs.

<!-- CLAIMS: C-004 -->
~~~sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2 || exit
work=$(mktemp -d) || exit
(
  set -e
  manifest=code/rust/sl2_transverse_vertex/Cargo.toml
  cargo build --manifest-path "$manifest" --release --locked --offline
  cargo run --manifest-path "$manifest" --release --locked --offline \
    > "$work/rust.txt"
  cmp results/sl2_transverse_vertex_rust.txt "$work/rust.txt"
  kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
  "$kernel" -noprompt -script code/wolfram/sl2_transverse_vertex.wl \
    > "$work/wolfram.txt"
  cmp results/sl2_transverse_vertex_wolfram.txt "$work/wolfram.txt"
)
~~~

## Replay the figure

<!-- CLAIMS: C-005 -->
Use the same terminal. Both curves record changes relative to the vertex with Pauli coefficient zero. Their ordinates are integrated over the loop frequency at fixed spatial loop momentum (DS-B86).

<!-- CLAIMS: C-006 -->
~~~sh
(
  set -e
  test -s "$work/rust.txt"
  figures="$PWD/figures"
  cp "$figures/sl2_transverse_vertex.tex" "$work/"
  cd "$work"
  sed '1d' rust.txt > sl2_vertex_kernel.csv
  cmp "$figures/sl2_vertex_kernel.csv" sl2_vertex_kernel.csv
  pdflatex -interaction=nonstopmode -halt-on-error sl2_transverse_vertex.tex
  pdftoppm -png -r 150 -singlefile sl2_transverse_vertex.pdf sl2_transverse_vertex
)
~~~
