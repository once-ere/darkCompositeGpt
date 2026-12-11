# Provenance of the one-loop transverse Pauli cutoff removal

<!-- CLAIMS: C-001 -->
The earlier SL2.2 check computed a trace at fixed spatial loop momentum. This calculation keeps the same unit-charge Euclidean conventions and instead integrates over all four loop-momentum components in the vacuum. It uses the centered Euclidean sharp cutoff and a smooth scalar kernel subtraction after combining denominators. The two momentum-subtraction conditions fix the finite value and slope of this form factor at zero squared probe momentum (DS-B86, DS-B87).

<!-- CLAIMS: C-002 -->
On 11 December 2026 the Rust program checked the general-momentum numerator against a direct matrix trace and integrated over the Feynman parameter by midpoint quadrature. The Wolfram kernel checked the symbolic numerator against an independent matrix representation, evaluated both regulated radial integrals exactly, and used high-precision numerical integration over the Feynman parameter. The locked offline Rust build also reproduced the original fixed-spatial-momentum output when run without a mode flag (DS-B86, DS-B87).

## Compile and replay

<!-- CLAIMS: C-003 -->
Start in the SL2 directory. The existing Rust crate contains both the original trace check and the new polarization mode. The replay compares the two Rust modes and the installed Wolfram kernel's result against their archives.

<!-- CLAIMS: C-004 -->
~~~sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2 || exit
work=$(mktemp -d) || exit
(
  set -e
  manifest=code/rust/sl2_transverse_vertex/Cargo.toml
  cargo build --manifest-path "$manifest" --release --locked --offline
  cargo run --manifest-path "$manifest" --release --locked --offline \
    > "$work/default.txt"
  cmp results/sl2_transverse_vertex_rust.txt "$work/default.txt"
  cargo run --manifest-path "$manifest" --release --locked --offline \
    -- --polarization > "$work/rust.txt"
  cmp results/sl2_pauli_polarization_rust.txt "$work/rust.txt"
  kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
  "$kernel" -noprompt -script code/wolfram/sl2_pauli_polarization.wl \
    > "$work/wolfram.txt"
  cmp results/sl2_pauli_polarization_wolfram.txt "$work/wolfram.txt"
)
~~~

## Rebuild the figure

<!-- CLAIMS: C-005 -->
Use the same terminal after running the calculation. The first panel uses the two finite-cutoff columns and their limiting value. The second uses the cutoff-removed form factor for two prescribed Pauli coefficients (DS-B87).

<!-- CLAIMS: C-006 -->
~~~sh
(
  set -e
  test -s "$work/rust.txt"
  figures="$PWD/figures"
  cp "$figures/sl2_pauli_polarization.tex" "$work/"
  cd "$work"
  awk -F, 'BEGIN{print "cutoff,sharp,smooth,limit"} /^DS-B87/{m++}
    m==1 && /^[0-9]/{print $1 "," $3 "," $4 "," $5}' rust.txt \
    > sl2_pauli_cutoff.csv
  awk 'BEGIN{print "u,small_c,large_c"} /^DS-B87/{m++}
    m==2 && /^[0-9]/' rust.txt > sl2_pauli_continuum.csv
  cmp "$figures/sl2_pauli_cutoff.csv" sl2_pauli_cutoff.csv
  cmp "$figures/sl2_pauli_continuum.csv" sl2_pauli_continuum.csv
  pdflatex -interaction=nonstopmode -halt-on-error sl2_pauli_polarization.tex
  pdftoppm -png -r 150 -singlefile sl2_pauli_polarization.pdf sl2_pauli_polarization
)
~~~
