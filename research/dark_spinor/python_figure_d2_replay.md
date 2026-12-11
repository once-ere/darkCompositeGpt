# Replay additional Python calculations and figure builds

## Python checks

<!-- CLAIMS: C-001 -->
Start in the research directory. The standard Python checks use the Python 3 interpreter and print a labeled result to standard output. The source headers give exact commands and the archived output paths. The comparisons are listed in the Python and figure replay evidence table under results. The figure table validator takes the figure directory as its only argument. The finite-grid exchange comparison takes the state exported by the named Rust binary. It independently reconstructs the lattice propagator, exchange and longitudinal Ward check (DS-F01, DS-F02, DS-B58, DS-B59).

<!-- CLAIMS: C-002 -->
```sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor || exit
work=$(mktemp -d) || exit
(
  set -e
  python3 -B code/python/check_figure_data.py figures > "$work/tables.txt"
  cmp results/figures_python.txt "$work/tables.txt"
  manifest=code/rust/mixed_pair_imbalance/Cargo.toml
  cargo build --manifest-path "$manifest" --release --locked --offline \
    --bin compact_exchange_dyson
  cargo run --manifest-path "$manifest" --release --locked --offline \
    --bin compact_exchange_dyson -- --state > "$work/state.csv"
  python3 -B code/python/compact_exchange_dyson.py "$work/state.csv" \
    > "$work/dyson.txt"
  cmp results/compact_exchange_dyson_python.txt "$work/dyson.txt"
  python3 -B code/python/pair_spectrum.py --csv > "$work/retarded.csv"
  cmp figures/pair_retarded_kernel.csv "$work/retarded.csv"
)
```

<!-- CLAIMS: C-003 -->
The checks cover frame and connection conventions, the constrained gas, pairing response, static screening, and the symmetric coframe variation. The independent pair spectrum script supplies the sampled real-frequency kernels below the two-particle threshold (L-D13, L-D14, L-D27, L-D31, L-D32, DS-B46, DS-B47, DS-B11, DS-B12, DS-B15, DS-B16).

## Figure build scripts

<!-- CLAIMS: C-004 -->
Use Cargo, the installed Wolfram application, Python 3, pdfTeX, PGFPlots, Poppler and GNU timeout. Both drivers copy completed artifacts into the project tree that runs them. Use the following scratch project layout to keep the archived files available for comparison. The first writes the two dimensionless pairing plots and their numerical records. The second writes the vector abundance curve and its Wolfram table validation (DS-F01, DS-F02, DS-G51).

<!-- CLAIMS: C-005 -->
```sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor || exit
(
  set -e
  : "${work:?Run the setup above first}"
  test_root="$work/plot-project"
  mkdir -p "$test_root/code/figures" "$test_root/figures" "$test_root/results"
  cp code/figures/*.sh code/figures/*.tex "$test_root/code/figures/"
  for language in python rust wolfram; do
    ln -s "$PWD/code/$language" "$test_root/code/$language"
  done
  bash "$test_root/code/figures/build_bcs_figures.sh"
  bash "$test_root/code/figures/build_zeugon_relic_figure.sh"
  for item in "$test_root"/figures/* "$test_root"/results/*; do
    archive=${item#"$test_root"/}
    case "$item" in
      *.pdf)
        pdftoppm -r 100 -singlefile "$item" "$work/new"
        pdftoppm -r 100 -singlefile "$archive" "$work/old"
        cmp "$work/new.ppm" "$work/old.ppm"
        ;;
      *) cmp "$item" "$archive" ;;
    esac
  done
)
```
