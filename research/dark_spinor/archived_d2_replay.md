# Replay the archived Rust and Wolfram calculations

## Tools and commands

<!-- CLAIMS: C-001 -->
The command below runs the 26 verification entries recorded for this set of archived calculations. Each row of the input table gives a language, a package manifest or script path, an optional Rust binary and program argument, an output path, and the check identifiers. A dash means the package default or no argument. The final columns give the baseline source revision and two SHA-256 digests. The table uses unquoted fields without embedded commas. A SHA-256 digest is a fingerprint of the file bytes.

<!-- CLAIMS: C-002 -->
Open Terminal in the project directory. Install stable Rust and Cargo. The charged-vector abundance package depends on the repository's pinned SolveIt solver revision. If that dependency is missing from your Cargo cache, fetch it first using the manifest and lockfile before running offline. The Wolfram commands use the installed Wolfram application's kernel.

<!-- CLAIMS: C-003 -->
```sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor || exit
# Run this fetch only if the pinned dependency is missing locally.
cargo fetch --locked --manifest-path code/rust/zeugon_boltzmann/Cargo.toml
```

<!-- CLAIMS: C-004 -->
```sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor || exit
kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
work=$(mktemp -d) || exit
(
  set -e
  # Skip the header and read the fixed columns in the retained record.
  IFS= read -r header
  count=0
  while IFS=, read -r lang entry bin flag archive rest || [ -n "$lang" ]; do
    name=${archive##*/}
    if [ "$lang" = rust ]; then
      set -- --manifest-path "$entry" --release --locked --offline
      if [ "$bin" != - ]; then set -- "$@" --bin "$bin"; fi
      cargo build "$@" </dev/null
      if [ "$flag" = - ]; then
        cargo run "$@" </dev/null > "$work/$name"
      else
        cargo run "$@" -- "$flag" </dev/null > "$work/$name"
      fi
    elif [ "$lang" = wolfram ]; then
      "$kernel" -noprompt -script "$entry" </dev/null > "$work/$name"
    else
      printf 'Unknown language %s\n' "$lang" >&2
      exit 1
    fi
    cmp "$archive" "$work/$name"
    printf 'Matched %s\n' "$archive"
    count=$((count + 1))
  done
  [ "$count" -eq 26 ]
) < results/archived_d2_replay_evidence.csv
```

<!-- CLAIMS: C-005 -->
The archived source set covers the Cartan fixed-point benchmark, spin and parity checks, neutral vacuum potential and response, pairing with a finite mismatch, and charged-vector rates and abundance. The recorded runs include the neutral potential curve, the abundance mass grid, and the alternative Coulomb-enhanced abundance mode (DS-G99i, DS-G47, DS-G52, DS-G53, DS-G56, DS-G57, DS-G62, DS-G63, DS-B28, DS-B29, DS-B30, DS-B31, DS-G30, DS-G32, DS-G38, DS-G39, DS-G41, DS-G50).
