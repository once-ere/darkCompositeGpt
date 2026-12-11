# Replay the Python verification and figure data

## Standalone checks

<!-- CLAIMS: C-001 -->
Use the installed Python 3 interpreter in Terminal. The scripts in this set use the Python standard library and, in some cases, another module in the same source directory. The option `-B` prevents bytecode cache files from being written. For a standalone script with no arguments, use the script stem and archive path from the first and fourth columns of the replay evidence CSV in the results directory. Set both variables below when changing the example.

<!-- CLAIMS: C-002 -->
```sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor || exit
work=$(mktemp -d) || exit
stem=neutral_vacuum
archive=results/neutral_vacuum_python.txt
(
  set -e
  python3 -B "code/python/$stem.py" > "$work/$stem.txt"
  cmp "$archive" "$work/$stem.txt"
)
```

<!-- CLAIMS: C-003 -->
The rank of a linear map is the dimension of its image. The standalone checks include exact rational rank comparisons for the first-derivative spinor equations, independent quadrature for the neutral saddle, and a charge-symmetric abundance estimate (L-D48, L-D49, DS-G56, DS-G57, DS-G36).

## Scripts with archived inputs and figure outputs

<!-- CLAIMS: C-004 -->
Run the following from the same research directory. The retarded charge response reads the stored gap profile, while the continuum response figure builder combines a Rust cutoff sweep with an independent Wolfram infinite-domain sample. The build gate compares the annotated content of a LaTeX manuscript against the CSV claims ledger. The plotting scripts write CSV using the original benchmark parameters and retained data (DS-B51, DS-B65, DS-G85, DS-G86).

<!-- CLAIMS: C-005 -->
```sh
(
  set -e
  : "${work:?Run the setup above first}"
  python3 -B code/python/mixed_pair_retarded_ward.py \
    figures/mixed_pair_off_shell_curve.csv > "$work/retarded.txt"
  cmp results/mixed_pair_retarded_ward_python.txt "$work/retarded.txt"
  python3 -B code/python/mixed_pair_standing_wave.py results \
    > "$work/standing.txt"
  cmp results/mixed_pair_standing_wave_python.txt "$work/standing.txt"
  python3 -B code/python/claims_gate.py --tex SL2/sl2_calculation_replay.tex \
    --ledger SL2/sl2_calculation_replay_claims.csv
  python3 -B code/python/continuum_bcs_response_curve.py results \
    "$work/continuum_bcs_response_curve.csv"
  cmp figures/continuum_bcs_response_curve.csv \
    "$work/continuum_bcs_response_curve.csv"
  for item in kinetic_moment_figure_data:kinetic_moment_predictions \
    pair_spatial_figure:pair_phase_speed rpa_shell_figure:rpa_screening_curve \
    screened_shell_figure:screened_shell_curve rotating_fluid:rotating_fluid_eos; do
    program=${item%:*}
    output=${item#*:}.csv
    if [ "$program" = rotating_fluid ]; then
      python3 -B "code/python/$program.py" --csv > "$work/$output"
    else
      python3 -B "code/python/$program.py" > "$work/$output"
    fi
    cmp "figures/$output" "$work/$output"
  done
)
```

## Standing-wave trial scan

<!-- CLAIMS: C-006 -->
The Python driver invokes the existing Rust binary. Use an isolated build directory and select the toolchain host explicitly to locate the test binary. The first run produces a candidate scan at the stated mismatch values. The refinement reruns selected candidates with larger quadrature orders (DS-B35, DS-B38, DS-B39).

<!-- CLAIMS: C-007 -->
```sh
(
  set -e
  : "${work:?Run the setup above first}"
  export CARGO_TARGET_DIR="$work/target"
  manifest=code/rust/mixed_pair_imbalance/Cargo.toml
  host=$(rustc -vV | awk '/^host: / {print $2}')
  cargo build --manifest-path "$manifest" --release --locked --offline \
    --target "$host" --bin nonlinear_standing_wave
  calc=code/python/mixed_pair_standing_scan.py
  bin="$CARGO_TARGET_DIR/$host/release/nonlinear_standing_wave"
  wave=figures/mixed_pair_nonlinear_curve.csv
  python3 -B "$calc" "$bin" "$wave" > "$work/standing_scan.csv"
  cmp figures/mixed_pair_standing_scan.csv "$work/standing_scan.csv"
  python3 -B "$calc" "$bin" "$wave" --fine-csv "$work/standing_scan.csv" \
    > "$work/standing_fine.txt"
  cmp results/mixed_pair_standing_scan_fine.txt "$work/standing_fine.txt"
)
```
