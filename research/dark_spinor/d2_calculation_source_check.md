# D2 calculation source and replay record

## Working directory and boundaries of the check

<!-- CLAIMS: C-001 -->
The inventory covers 282 Rust, Wolfram, Python, and shell sources, including figure builders, in `code` and `SL2/code` under `research/dark_spinor`. Every source contains comments or command notes. This correction added or expanded comments or invocation notes in 187 of those files. The remaining 95 already contained comments. The file `d2_source_inventory.csv` in the results directory gives a command reference for every source and distinguishes changed files from files with existing comments.

<!-- CLAIMS: C-002 -->
The Cargo check used the 44 manifests in those same calculation directories. Every package has a lockfile and package-local build instructions. All targets built with locked offline release settings. Eleven packages now explicitly declare their own workspace so that Cargo resolves the package locally. The file `d2_rust_builds.csv` in the results directory lists the corresponding manifests, lockfiles and instruction files.

## Run a package or a script

<!-- CLAIMS: C-003 -->
From Terminal, set `manifest` to the manifest named by the package's build instructions. Add `--all-targets` to the build command to compile all targets, including named executable entry points. `cargo run` selects a default binary when the package defines one or provides a single binary. Specify `--bin NAME` before the argument separator to select a different executable. Give a documented program option after `--`. The example uses the SL2 normal-response package and compares its archived standard output (DS-B83, DS-B84).

<!-- CLAIMS: C-004 -->
```sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor || exit
work=$(mktemp -d) || exit
(
  set -e
  manifest=SL2/code/rust/sl2_normal_response/Cargo.toml
  cargo build --manifest-path "$manifest" --all-targets \
    --release --locked --offline
  cargo run --manifest-path "$manifest" --release --locked --offline \
    > "$work/rust.txt"
  cmp SL2/results/sl2_normal_response_rust.txt "$work/rust.txt"
  kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
  "$kernel" -noprompt -script SL2/code/wolfram/sl2_normal_response.wl \
    > "$work/wolfram.txt"
  cmp SL2/results/sl2_normal_response_wolfram.txt "$work/wolfram.txt"
)
```

<!-- CLAIMS: C-005 -->
For any new calculation, comment the definitions, reasoning and numerical choices where they enter the source. Record the command, working directory, tool versions, inputs, arguments and executed outputs. Identify each reported value by its calculation check and preserve the evidence before publishing. Give any new Rust calculation a Cargo manifest, lockfile and package-local build instructions.
