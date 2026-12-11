# Replay the finite-range pairing and transverse feedback calculations

## Run the calculations

<!-- CLAIMS: C-001 -->
Open Terminal in the project root. Each Rust package uses the stable toolchain, its own manifest and lockfile, and the standard library. The functions below save standard output to a temporary directory and compare it with the retained result. A blank comparison from `cmp` means that the saved bytes match.

<!-- CLAIMS: C-002 -->
```sh
cd /Users/nsh/Developer/github/darkCompositeGpt || exit
base=research/dark_spinor
kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
work=$(mktemp -d) || exit
(
  set -e
  run_rust() {
    archive=$1
    shift
    cargo run --manifest-path "$pkg" --release --locked --offline \
      -- "$@" > "$work/$archive"
    cmp "$base/results/$archive" "$work/$archive"
  }
  pkg="$base/code/rust/continuum_yukawa_gap/Cargo.toml"
  cargo build --manifest-path "$pkg" --release --locked --offline
  run_rust continuum_yukawa_gap_rust.csv
  run_rust continuum_yukawa_vertex_rust.csv --vertex
  run_rust continuum_yukawa_uniform_rust.csv --screen-uniform
  run_rust continuum_yukawa_transverse_rust.csv --screen-transverse
  pkg="$base/code/rust/continuum_transverse_feedback/Cargo.toml"
  cargo build --manifest-path "$pkg" --release --locked --offline
  f=continuum_transverse_feedback
  run_rust "${f}_rust.csv"
  run_rust "${f}_fine_rust.csv" --fine
  run_rust "${f}_extra_rust.csv" --extra-cutoffs
  run_rust "${f}_profile_rust.csv" --frequencies
  run_rust "${f}_probe_rust.csv" --probe
  run_rust "${f}_boson_rust.csv" --bosons
  export DARK_FEEDBACK_PROFILE="$PWD/$base/results/${f}_profile_rust.csv"
  for stem in continuum_yukawa_gap continuum_yukawa_transverse "$f"; do
    "$kernel" -noprompt -script "$base/code/wolfram/$stem.wl" \
      > "$work/${stem}_wolfram.txt"
    cmp "$base/results/${stem}_wolfram.txt" "$work/${stem}_wolfram.txt"
  done
)
```

<!-- CLAIMS: C-003 -->
The first package uses two finite-range Yukawa interactions. It maps the upper momentum interval to a bounded numerical coordinate, solves the gap on this radial grid, and compares two paths used to couple the nonlocal pair to the current probe. Its response modes separately check the uniform limit and the finite-transfer current kernel, including the quadratic pair insertion (DS-B71, DS-B72, DS-B73, DS-B74).

<!-- CLAIMS: C-004 -->
The second package computes the feedback of a prescribed transverse exchange on a frequency-dependent, separable gap. Matsubara frequencies are the discrete imaginary frequencies at finite temperature. The output modes vary the Matsubara and radial cutoffs, tabulate the fermion and boson profiles, and compare changes under a pair source. The last Wolfram script independently evaluates the projected equations at the archived Rust profile. It reads the file named by `DARK_FEEDBACK_PROFILE` when set. To follow the default archive lookup, run the script from the repository root with that variable unset (DS-B75, DS-B76).

## Rebuild and compare the figures

<!-- CLAIMS: C-005 -->
Run this block from the project root after the first block, with `work` and `base` still set. Compile with pdfTeX and PGFPlots. Poppler renders both PDFs to PPM raster files at the same resolution for the comparison. The two Yukawa plots read their retained CSV columns, and the feedback figure reads the archived profile itself (DS-B71, DS-B72, DS-B74, DS-B75, DS-B76).

<!-- CLAIMS: C-006 -->
```sh
(
  set -e
  : "${work:?Run the setup above first}" "${base:?Run the setup above first}"
  original="$PWD/$base/figures"
  mkdir -p "$work/figures" "$work/results"
  cp "$original"/continuum_yukawa_curves.tex "$work/figures/"
  cp "$original"/continuum_yukawa_cutoff_curve.csv "$work/figures/"
  cp "$original"/continuum_yukawa_vertex_curve.csv "$work/figures/"
  cp "$original"/yukawa_transverse_screening_curve.tex "$work/figures/"
  cp "$original"/yukawa_transverse_screening_curve.csv "$work/figures/"
  cp "$original"/continuum_transverse_feedback_profile.tex "$work/figures/"
  cp "$base/results/continuum_transverse_feedback_profile_rust.csv" \
    "$work/results/"
  cd "$work/figures"
  for plot in *.tex; do
    pdflatex -interaction=nonstopmode -halt-on-error "$plot"
    stem=${plot%.tex}
    pdftoppm -r 100 -singlefile "$stem.pdf" "$stem-new"
    pdftoppm -r 100 -singlefile "$original/$stem.pdf" "$stem-old"
    cmp "$stem-old.ppm" "$stem-new.ppm"
  done
)
```
