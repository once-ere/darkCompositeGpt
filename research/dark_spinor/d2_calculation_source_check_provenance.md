# Provenance of the D2 calculation source and replay record

<!-- CLAIMS: C-001 -->
On 11 December 2026, Codex verified the source inventory in the local project. The scanned directories were `research/dark_spinor/code` and `research/dark_spinor/SL2/code`. The inventory excluded build output under Cargo target directories and included source files with Rust, Wolfram, Python and shell extensions. The comment check establishes presence. The separate replay evidence records individual executed results from the correction.

<!-- CLAIMS: C-002 -->
The Rust package check built every manifest in the scanned directories with Cargo using `--all-targets --release --locked --offline` and the package's own manifest. A temporary target directory kept the verification build separate from the checkout. It used Rust 1.100.1. The inventory and all-targets build table contain the recorded paths and results.

<!-- CLAIMS: C-003 -->
The last invocation clarification ran ten Wolfram scripts with the installed Wolfram kernel in script mode. Their standard outputs and the three BCS table files reproduced the archived bytes. The command-header replay table in `results/d2_command_header_replay.csv` records the baseline Git revisions and paired SHA-256 digests. Those digests are fingerprints of the archive and replay files (DS-B83, DS-B84, DS-G97b, DS-G97h, DS-B80).

## Reproduce the complete package build check

<!-- CLAIMS: C-004 -->
Run this from the project research directory. The shell stops at the first failed manifest. The package directories are one level below each Rust source root. Keep each lockfile next to its manifest. The offline builds require the locked dependencies to be present in the Cargo cache.

<!-- CLAIMS: C-005 -->
```sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor || exit
(
  set -e
  scratch=$(mktemp -d)
  export CARGO_TARGET_DIR="$scratch"
  for manifest in code/rust/*/Cargo.toml SL2/code/rust/*/Cargo.toml; do
    test -f "${manifest%/*}/Cargo.lock"
    test -f "${manifest%/*}/BUILD_INSTRUCTIONS.txt"
    cargo build --manifest-path "$manifest" --all-targets \
      --release --locked --offline
  done
)
```
