# Provenance of the archived calculation replay

<!-- CLAIMS: C-001 -->
On 11 December 2026, Codex added explanatory comments to eight previously uncommented Rust files and 15 previously uncommented Wolfram scripts. The Git diff that introduces this record shows the comments and the Rust build instructions. Each changed Wolfram script gives its exact command and archived output path. The CSV `results/archived_d2_replay_evidence.csv` records each package or script, selected mode, check identifier, baseline source revision, and the byte-comparison digests.

<!-- CLAIMS: C-002 -->
The verification built and executed the Rust programs from the local checkout with locked offline release settings, using `rustc 1.100.1`. The installed Wolfram kernel ran the Wolfram scripts. The exact tools and options are recorded in the archived replay toolchain record. All 26 outputs matched the retained text files and figure data by direct byte comparison. The combined record includes 11 Rust executions and 15 Wolfram executions (DS-G99i, DS-G30, DS-G32, DS-G34, DS-G35, DS-G36, DS-G37, DS-G38, DS-G39, DS-G40, DS-G41, DS-G42, DS-G43, DS-G44, DS-G45, DS-G46, DS-G47, DS-G48, DS-G49, DS-G50, DS-G52, DS-G53, DS-G54, DS-G55, DS-G56, DS-G57, DS-G58, DS-G59, DS-G62, DS-G63, DS-G64, DS-G65, DS-B26, DS-B27, DS-B28, DS-B29, DS-B30, DS-B31).

## Representative offline Rust build and Wolfram run

<!-- CLAIMS: C-003 -->
Run the following pair from the research directory to verify the default neutral-vacuum archive. `cmp` checks for byte agreement with each retained output (DS-G56, DS-G57).

<!-- CLAIMS: C-004 -->
```sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor || exit
kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
work=$(mktemp -d) || exit
(
  set -e
  manifest=code/rust/neutral_vacuum/Cargo.toml
  cargo build --manifest-path "$manifest" --release --locked --offline
  cargo run --manifest-path "$manifest" --release --locked --offline \
    > "$work/rust.txt"
  "$kernel" -noprompt -script code/wolfram/neutral_vacuum.wl \
    > "$work/wolfram.txt"
  cmp results/neutral_vacuum_rust.txt "$work/rust.txt"
  cmp results/neutral_vacuum_wolfram.txt "$work/wolfram.txt"
)
```
