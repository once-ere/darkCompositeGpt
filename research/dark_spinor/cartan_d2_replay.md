# Replay the Cartan damping and transverse-response checks

## Build and run

<!-- CLAIMS: C-001 -->
Start in the dark spinor research directory. Use stable Cargo and the Wolfram kernel shipped with the installed application. Each named Rust package has its own manifest and lockfile. The `--locked` option uses the retained dependency resolution. The `--offline` option avoids registry access. The programs print to standard output, redirected below into temporary files.

<!-- CLAIMS: C-002 -->
```sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor || exit
kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
work=$(mktemp -d) || exit
(
  set -e
  for name in cartan_rank_cycle cartan_determinant_corner \
    cartan_abel_finite_part transverse_ward_completion; do
    pkg="code/rust/$name/Cargo.toml"
    ext=csv
    if [ "$name" = cartan_rank_cycle ]; then ext=txt; fi
    cargo build --manifest-path "$pkg" --release --locked --offline
    cargo run --manifest-path "$pkg" --release --locked --offline \
      > "$work/${name}_rust.$ext"
    cmp "results/${name}_rust.$ext" "$work/${name}_rust.$ext"
  done
  pkg=code/rust/cartan_abel_finite_part/Cargo.toml
  cargo run --manifest-path "$pkg" --release --locked --offline \
    -- --double-soft > "$work/cartan_abel_double_soft_rust.csv"
  name=cartan_abel_double_soft_rust.csv
  cmp "results/$name" "$work/$name"
  for name in cartan_rank_cycle cartan_determinant_corner \
    cartan_abel_finite_part cartan_abel_double_soft transverse_ward_completion; do
    "$kernel" -noprompt -script "code/wolfram/$name.wl" \
      > "$work/${name}_wolfram.txt"
    cmp "results/${name}_wolfram.txt" "$work/${name}_wolfram.txt"
  done
)
```

<!-- CLAIMS: C-003 -->
The Cartan checks integrate real auxiliary coordinates with positive damping. The rank check uses the dimension of the column space of the mixed quadratic matrix. For a real matrix, its singular values are the nonnegative square roots of the eigenvalues of its transpose times itself. The finite-part checks subtract the specified logarithm before taking damping to zero, for cases with one or two vanishing singular values. The determinant-only corner check tests a differently scaled positive-damping limit. The response check compares two transverse current insertions, each with zero contraction against the momentum transfer (DS-G99v, DS-G99w, DS-G99x, DS-G97a, DS-B77).

## Rebuild the three figures

<!-- CLAIMS: C-004 -->
With `work` set in the first section, prepare a temporary copy and run pdfTeX with PGFPlots. The source comments identify the plotted columns and the limiting curves. In the finite-part plot, the single-direction data use matching radius 0.75 (DS-G99w, DS-G99x).

<!-- CLAIMS: C-005 -->
```sh
(
  set -e
  mkdir -p "$work/figures" "$work/results"
  original="$PWD/figures"
  cp figures/cartan_rank_cycle_log.tex \
    figures/cartan_rank_cycle_log.csv "$work/figures/"
  cp figures/cartan_abel_local_finite_part_errors.tex \
    figures/cartan_abel_local_finite_part_errors.csv "$work/figures/"
  cp figures/su22_completion_checks.tex "$work/figures/"
  cp results/cartan_determinant_corner_rust.csv \
    results/transverse_ward_completion_rust.csv \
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
