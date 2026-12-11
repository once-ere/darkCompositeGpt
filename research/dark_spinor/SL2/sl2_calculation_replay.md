# Build and replay the SL2 calculations

## Tools and working directory

<!-- CLAIMS: C-001 -->
Start in macOS Terminal. The repository checkout below contains eight standalone Rust packages. Cargo reads each package's `Cargo.toml` and uses its `Cargo.lock`. The packages use the Rust standard library. The Wolfram sources are plain-text scripts run by the installed Wolfram application. Start each section from the SL2 directory.

<!-- CLAIMS: C-002 -->
```sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/SL2 || exit
kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
work=$(mktemp -d) || exit
```

## Standard Rust and Wolfram calculations

<!-- CLAIMS: C-003 -->
The stem is the common name of the package, script, and output. A check identifier is the label printed with the corresponding result. The following commands build and run the eight standard pairs and compare the output with the archive. Cargo's diagnostic messages appear on the terminal. The `cmp` command prints nothing when the two files match. A failed build, calculation, or comparison ends its loop with a diagnostic.

<!-- CLAIMS: C-004 -->
```sh
(
  set -e
  for stem in sl2_foundation sl2_einstein_cartan sl2_lattice \
    sl2_matter_benchmarks sl2_transverse_projection sl2_neutral_thermal \
    sl2_normal_response sl2_single_plaquette; do
    manifest="code/rust/$stem/Cargo.toml"
    cargo build --manifest-path "$manifest" --release --locked --offline
    cargo run --manifest-path "$manifest" --release --locked --offline \
      > "$work/${stem}_rust.txt"
    DARK_SL2_CONTORSION_GAUSSIAN=0 "$kernel" -noprompt -script \
      "code/wolfram/$stem.wl" > "$work/${stem}_wolfram.txt"
    cmp "results/${stem}_rust.txt" "$work/${stem}_rust.txt"
    cmp "results/${stem}_wolfram.txt" "$work/${stem}_wolfram.txt"
  done
)
```

<!-- CLAIMS: C-005 -->
The foundation package checks the Lorentz spin action, internal gauge and parity algebra, and radial Haar measure. Haar measure is a group-invariant integration measure. The Einstein–Cartan package checks stationary contorsion, the difference between the independent and torsion-free spin connections. The lattice package compares gauge-transformed link quantities and the classical curvature at successive spacings (DS-G97b, DS-G97c, DS-G97d, DS-G97e, DS-G97f).

<!-- CLAIMS: C-006 -->
The matter benchmarks give a scattering-length-subtracted contact gap and the sharp-cutoff neutral vacuum energy relative to the normal state. The transverse projection solves for an anomalous self-energy and a frequency coefficient in a two-momentum-patch approximation. The thermal package checks the finite-cutoff neutral thermal saddle and a zero-momentum response pole (DS-B78, DS-B79, DS-B80, DS-B81, DS-B82).

<!-- CLAIMS: C-007 -->
The normal-response package checks the tree-level exchange in the total-charge-zero sector and the density and current response of a normal gas. The single-plaquette package checks positive damping removal with one group link integrated and three boundary links fixed (DS-B83, DS-B84, DS-G97h).

## Additional calculation modes

<!-- CLAIMS: C-008 -->
Run the Einstein–Cartan Gaussian mode explicitly to obtain its source-modulus and phase tables. The additional Wolfram transverse script checks the contraction and tail estimates used for removing the frequency cutoff in the projected equations (DS-G97g, DS-B81).

<!-- CLAIMS: C-009 -->
```sh
(
  set -e
  manifest=code/rust/sl2_einstein_cartan/Cargo.toml
  cargo run --manifest-path "$manifest" --release --locked --offline \
    -- --gaussian > "$work/sl2_contorsion_gaussian_rust.txt"
  DARK_SL2_CONTORSION_GAUSSIAN=1 "$kernel" -noprompt -script \
    code/wolfram/sl2_einstein_cartan.wl \
    > "$work/sl2_contorsion_gaussian_wolfram.txt"
  "$kernel" -noprompt -script code/wolfram/sl2_transverse_contraction.wl \
    > "$work/sl2_transverse_contraction_wolfram.txt"
  for name in sl2_contorsion_gaussian_rust sl2_contorsion_gaussian_wolfram \
    sl2_transverse_contraction_wolfram; do
    cmp "results/$name.txt" "$work/$name.txt"
  done
)
```

## Build the six existing figures

<!-- CLAIMS: C-010 -->
From the same SL2 directory, copy the plot sources and their comma-separated data to the temporary directory. Each plot source identifies how its curves are formed. This build uses a TeX installation with PGFPlots and Poppler for the PNG export.

<!-- CLAIMS: C-011 -->
```sh
(
  set -e
  mkdir -p "$work/figures"
  plots="$PWD/figures"
  cp figures/*.tex figures/*.csv "$work/figures/"
  cd "$work/figures"
  for source in *.tex; do
    stem=${source%.tex}
    pdflatex -interaction=nonstopmode -halt-on-error "$source"
    pdftoppm -r 100 -singlefile "$stem.pdf" "$stem-new"
    pdftoppm -r 100 -singlefile "$plots/$stem.pdf" "$stem-old"
    cmp "$stem-old.ppm" "$stem-new.ppm"
    pdftoppm -r 150 -png -singlefile "$stem.pdf" "$stem"
  done
)
```

<!-- CLAIMS: C-012 -->
The six data tables come from the printed radial Haar samples, lattice spacing sweep, Gaussian source comparison, Matsubara tail bounds, thermal pole sweep, and vacuum cutoff sweep. The corresponding Rust result stems are foundation, lattice, contorsion Gaussian, transverse projection, neutral thermal, and matter benchmarks (DS-G97d, DS-G97f, DS-G97g, DS-B79, DS-B80, DS-B82).

## Required record for future calculations

<!-- CLAIMS: C-013 -->
Before publishing a calculation, describe its inputs, conventions, numerical method, and validation at the corresponding steps in the source. Give the working directory, tool invocation, arguments or environment variables, expected output, and check identifier. Preserve the executed output and record its original source revision and limitations. Give every Rust calculation a Cargo package and a package-local build instruction file. Apply this procedure to figures and reported derived values as well.
