# Provenance of the finite-range pairing and feedback replay

<!-- CLAIMS: C-001 -->
On 11 December 2026, Codex added source comments to the finite-range pairing and projected-feedback Rust packages, three Wolfram checks, and three figure sources. This revision documents the quadrature measure, form factors, analytic reference sums, finite cutoff differences, induced current vertex, and convergence comparisons. It preserves the prior equation implementations. The Git diff that introduces this record contains the comments and the additions to the two packages' build instructions (DS-B71, DS-B72, DS-B73, DS-B74, DS-B75, DS-B76).

<!-- CLAIMS: C-002 -->
The workloads were built with `rustc 1.100.1` through Cargo with locked offline release settings, and Wolfram checks ran through the kernel inside the installed Wolfram application. Ten Rust executions and three Wolfram executions produced the same output bytes as the retained runs. The three figure sources were compiled with pdfTeX and compared with the retained PDFs by rendering at 100 dots per inch. The output and raster SHA-256 pairs are recorded in `results/pairing_d2_replay_evidence.csv` (DS-B71, DS-B72, DS-B73, DS-B74, DS-B75, DS-B76).

## Reproduce one archived feedback profile

<!-- CLAIMS: C-003 -->
Run from the project root. The command shows the Rust mode used to generate the input profile and passes that result explicitly to the independent Wolfram evaluation. The Wolfram output is a forward-map comparison at the archived state (DS-B75, DS-B76).

<!-- CLAIMS: C-004 -->
```sh
cd /Users/nsh/Developer/github/darkCompositeGpt || exit
base=research/dark_spinor
work=$(mktemp -d) || exit
kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
(
  set -e
  f=continuum_transverse_feedback
  pkg="$base/code/rust/$f/Cargo.toml"
  cargo build --manifest-path "$pkg" --release --locked --offline
  cargo run --manifest-path "$pkg" --release --locked --offline \
    -- --frequencies > "$work/profile.csv"
  cmp "$base/results/${f}_profile_rust.csv" "$work/profile.csv"
  DARK_FEEDBACK_PROFILE="$work/profile.csv" "$kernel" -noprompt \
    -script "$base/code/wolfram/$f.wl" > "$work/residual.txt"
  cmp "$base/results/${f}_wolfram.txt" "$work/residual.txt"
)
```
