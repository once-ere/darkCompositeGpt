# Provenance of the SL2 cubic-curvature and continuum check

<!-- CLAIMS: C-001 -->
The published physical input is the pure Einstein gravity two-loop ultraviolet divergence. The local example retains Lorentz signature $(+---)$ and uses the ordered cubic contraction in the cited counterterm. The numerical witness computes the curvature invariant at one point. The divergence and its role in renormalization come from the scattering amplitudes. [Goroff and Sagnotti, Nuclear Physics B 266, 709–736](https://doi.org/10.1016/0550-3213(86)90193-8). [Abreu et al., equations 1–3](https://arxiv.org/html/2002.12374v2).

<!-- CLAIMS: C-002 -->
Rust fills the lower curvature components with exact integers, checks the Bianchi residual, and sums the six ordered contraction indices with integer arithmetic. Installed Wolfram checks the Bianchi and Ricci contractions symbolically for the zero-trace family $(x,y,-x-y)$ with real $x,y$. Its mixed curvature matrix has one ordered index pair per row and column. The symbolic contraction for the family $(-2s,s,s)$ is $96s^3$, where $s$ is the scale. The five Rust samples agree with that polynomial and give zero Ricci contraction (DS-G97i).

<!-- CLAIMS: C-003 -->
On 11 December 2026, stable Rust 1.100.1 and the installed Wolfram application supplied the verification. From Terminal, use the following commands to compile, run and compare both programs. The Cargo package has no external dependencies (DS-G97i).

<!-- CLAIMS: C-004 -->
    cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2 || exit
    work=$(mktemp -d) || exit
    (
      set -e
      manifest=code/rust/sl2_cubic_curvature/Cargo.toml
      cargo build --manifest-path "$manifest" --release --locked --offline
      cargo run --manifest-path "$manifest" --release --locked --offline \
        > "$work/rust.txt"
      kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
      "$kernel" -noprompt -script code/wolfram/sl2_cubic_curvature.wl \
        > "$work/wolfram.txt"
      cmp results/sl2_cubic_curvature_rust.txt "$work/rust.txt"
      cmp results/sl2_cubic_curvature_wolfram.txt "$work/wolfram.txt"
    )

## Rebuild the plot

<!-- CLAIMS: C-005 -->
In the same Terminal after the preceding check, extract the Rust table and compare it with the figure input. The markers show exact integer contractions and the line shows the symbolic polynomial. Compile with pdfTeX and PGFPlots (DS-G97i).

<!-- CLAIMS: C-006 -->
    (
      set -e
      test -n "$work"
      figures="$PWD/figures"
      cp "$figures/sl2_cubic_curvature_curve.tex" "$work/"
      cd "$work"
      sed -n '/^scale,/,$p' rust.txt > sl2_cubic_curvature_curve.csv
      cmp "$figures/sl2_cubic_curvature_curve.csv" sl2_cubic_curvature_curve.csv
      pdflatex -interaction=nonstopmode -halt-on-error sl2_cubic_curvature_curve.tex
    )
