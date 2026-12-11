# Provenance of the SL2 pair exchange and normal-state response

<!-- CLAIMS: C-001 -->
The adjoint charge states come from diagonalizing the third generator in the spin-one representation. Wolfram projects the tensor product of the generators onto the weight-zero subspace and performs the symmetric and antisymmetric basis change. Rust independently checks the two-by-two characteristic equation at the benchmark momentum. The two opposite-parity species, equal masses, and fixed residual gauge generator are the selected model inputs (DS-G97c, DS-B83).

<!-- CLAIMS: C-002 -->
The normal-state benchmark sets $m_f=3$, $k_F=2$, $g_d=0.4$, and zero temperature, with two spins and four charged species components. Rust independently integrates the two-dimensional angular and radial response and forms the longitudinal component by its original integral. Wolfram differentiates the analytic angular primitive and integrates the resulting radial expressions with high working precision. For zero frequency the two implementations use the analytic angular principal value and split the remaining radial interval at the logarithm. The numerical residual and exact tensor contraction use the Euclidean frequency sign printed in the result (DS-B84).

<!-- CLAIMS: C-003 -->
The locked Rust package and installed Wolfram application ran from the local workspace on 11 December 2026. The normal-response Rust and Wolfram rows of the SL2 D2 replay evidence record matching SHA-256 digests for the retained and replayed standard outputs. Start in the SL2 research directory to rerun both implementations (DS-B83, DS-B84).

<!-- CLAIMS: C-004 -->
```sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2 || exit
work=$(mktemp -d) || exit
(
  set -e
  manifest=code/rust/sl2_normal_response/Cargo.toml
  cargo build --manifest-path "$manifest" --release --locked --offline
  cargo run --manifest-path "$manifest" --release --locked --offline \
    > "$work/rust.txt"
  kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
  "$kernel" -noprompt -script code/wolfram/sl2_normal_response.wl \
    > "$work/wolfram.txt"
  cmp results/sl2_normal_response_rust.txt "$work/rust.txt"
  cmp results/sl2_normal_response_wolfram.txt "$work/wolfram.txt"
)
```

## Reproduce the figure tables

<!-- CLAIMS: C-005 -->
Complete the run above in the same Terminal before running this block. Build the figure with pdfTeX and PGFPlots. The two panels show static polarizations at decreasing momentum and the two screened propagators at fixed momentum and three frequencies. The figure uses the printed Rust samples (DS-B84).

<!-- CLAIMS: C-006 -->
```sh
(
  set -e
  : "${work:?Run the setup above first}"
  figs="$PWD/figures"
  cp "$figs/sl2_normal_response_curves.tex" "$work/"
  cd "$work"
  awk 'BEGIN{print "q,chi,transverse"}
       /nu=0 density_polarization=/{
         for(i=2;i<=5;i++)sub(/^[^=]*=/,"",$i)
         print $2 "," $4 "," $5
       }' rust.txt > sl2_static_response.csv
  awk 'BEGIN{print "nu,D00,DT"}
       /D00=/{
         for(i=2;i<=7;i++)sub(/^[^=]*=/,"",$i)
         print $3 "," $6 "," $7
       }' rust.txt > sl2_dynamic_response.csv
  cmp "$figs/sl2_static_response.csv" sl2_static_response.csv
  cmp "$figs/sl2_dynamic_response.csv" sl2_dynamic_response.csv
  pdflatex -interaction=nonstopmode -halt-on-error sl2_normal_response_curves.tex
)
```
