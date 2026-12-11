# Provenance of the normal-state forward-screening check

<!-- CLAIMS: C-001 -->
The model uses the SL2.2 charged-component normalization and the normal-state polarization on a fixed flat background. The calculation retains the frequency dependence at the bare-current one-loop order and treats the static formula separately at zero frequency. The subtraction is made in squared spatial transfer inside the angle-independent pairing kernel (DS-B84, DS-B88).

<!-- CLAIMS: C-002 -->
On 11 December 2026 Rust evaluated the analytically angle-integrated density loop by midpoint quadrature. It subtracted the leading forward coefficient inside the loop integral and used a series for the logarithm at small argument. Wolfram verified the two small-transfer coefficients symbolically and used nested high-precision adaptive integrals for independent checks. The default Rust calculation still produced the archived response table (DS-B84, DS-B88).

## Compile and replay

<!-- CLAIMS: C-003 -->
Use stable Rust and Cargo in the SL2 directory. The Wolfram command invokes the installed application. The comparisons use files produced during the replay.

<!-- CLAIMS: C-004 -->
~~~sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2 || exit
work=$(mktemp -d) || exit
(
  set -e
  manifest=code/rust/sl2_normal_response/Cargo.toml
  cargo build --manifest-path "$manifest" --release --locked --offline
  cargo run --manifest-path "$manifest" --release --locked --offline \
    > "$work/default.txt"
  cargo run --manifest-path "$manifest" --release --locked --offline \
    -- --forward > "$work/rust.txt"
  cmp results/sl2_normal_response_rust.txt "$work/default.txt"
  cmp results/sl2_forward_screening_rust.txt "$work/rust.txt"
  kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
  "$kernel" -noprompt -script code/wolfram/sl2_forward_screening.wl \
    > "$work/wolfram.txt"
  cmp results/sl2_forward_screening_wolfram.txt "$work/wolfram.txt"
)
~~~

## Rebuild the figure

<!-- CLAIMS: C-005 -->
Continue in the same terminal. The density panel uses all the transfer samples in the Rust table. The angular panel compares the full and subtracted kernels at unequal radial momenta (DS-B88).

<!-- CLAIMS: C-006 -->
~~~sh
(
  set -e
  test -s "$work/rust.txt"
  figures="$PWD/figures"
  cp "$figures/sl2_forward_screening.tex" "$work/"
  cd "$work"
  awk 'BEGIN{print "q,nu,chi,scaled_propagator,scaled_forward_limit"}
    /^DS-B88/{m++} m==1 && /^[0-9]/' rust.txt > sl2_forward_density.csv
  awk -F, 'BEGIN{print "p_minus_k,nu,angular_kernel,logarithm,remainder"}
    /^DS-B88/{m++} m==2 && /^[0-9]/ && $1>0' rust.txt \
    > sl2_forward_angular.csv
  cmp "$figures/sl2_forward_density.csv" sl2_forward_density.csv
  cmp "$figures/sl2_forward_angular.csv" sl2_forward_angular.csv
  pdflatex -interaction=nonstopmode -halt-on-error sl2_forward_screening.tex
  pdftoppm -png -r 150 -singlefile sl2_forward_screening.pdf sl2_forward_screening
)
~~~
