# Replay the expanded Wolfram calculation scripts

## Use the installed application kernel

<!-- CLAIMS: C-001 -->
Open Terminal in the project research directory. Every script in this pass starts with its exact command and expected output path. In the example below, the variable `stem` is the calculation filename without its `.wl` extension. The script's standard output is written to a temporary directory and compared byte for byte with the retained archive. The script paths and input requirements are listed in the replay evidence CSV in the results directory.

<!-- CLAIMS: C-002 -->
```sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor || exit
kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
work=$(mktemp -d) || exit
stem=lord_bw_jets
(
  set -e
  "$kernel" -noprompt -script "code/wolfram/$stem.wl" \
    > "$work/$stem.txt"
  cmp "results/${stem}_wolfram.txt" "$work/$stem.txt"
)
```

<!-- CLAIMS: C-003 -->
The comments explain mathematical operations omitted from the earlier headings. Examples include retaining all independent auxiliary matrix entries, extracting the Lorentz part of the dressed connection, comparing kernels of first-derivative spinor maps, identifying the phase-response threshold, and including both exchange orderings for the vector annihilation amplitude (DS-G94, DS-G99s, DS-G99z, L-D48, L-D49, DS-B11, DS-B12, DS-G27, DS-G28, DS-G31, DS-G32).

## Static response requires the Rust matrix export

<!-- CLAIMS: C-004 -->
First compile the named Rust binary. Its matrix mode constructs the input for the independent Wolfram solve. The `DARK_STATIC_RESPONSE_MATRIX` variable must name that exported matrix. Keep the companion lockfile for the locked build (DS-B48, DS-B49).

<!-- CLAIMS: C-005 -->
```sh
(
  set -e
  : "${work:?Run the setup above first}" "${kernel:?Set the kernel above}"
  manifest=code/rust/mixed_pair_imbalance/Cargo.toml
  cargo build --manifest-path "$manifest" --bin off_shell_gap \
    --release --locked --offline
  cargo run --manifest-path "$manifest" --bin off_shell_gap \
    --release --locked --offline -- --static-matrix > "$work/matrix.csv"
  DARK_STATIC_RESPONSE_MATRIX="$work/matrix.csv" "$kernel" -noprompt \
    -script code/wolfram/mixed_pair_static_response.wl > "$work/static.txt"
  cmp results/mixed_pair_static_response_wolfram.txt "$work/static.txt"
)
```

## Vector relic table

<!-- CLAIMS: C-006 -->
The vector relic table check uses the retained CVODE mass grid. Provide its directory with `ZEUGON_RELIC_FIGURE_DIR`. From the research directory the value `$PWD/figures` selects the archived plot data (DS-G51).

<!-- CLAIMS: C-007 -->
```sh
(
  set -e
  : "${work:?Run the setup above first}" "${kernel:?Set the kernel above}"
  ZEUGON_RELIC_FIGURE_DIR="$PWD/figures" "$kernel" -noprompt \
    -script code/wolfram/zeugon_relic_curve.wl > "$work/relic.txt"
  cmp results/zeugon_relic_curve_wolfram.txt "$work/relic.txt"
)
```
