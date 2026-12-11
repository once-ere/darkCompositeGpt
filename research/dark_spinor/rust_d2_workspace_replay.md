# Build the standalone Rust calculation packages

## Build and compare a documented result

<!-- CLAIMS: C-001 -->
Every package in this pass has a package directory, manifest, lockfile, and package-local instructions. A Cargo workspace defines package membership and the location of the shared lockfile and default target directory. The repaired packages declare a standalone workspace at the bottom of their own manifests. Their local workspace declaration lets Cargo build them without searching parent manifests for workspace membership.

<!-- CLAIMS: C-002 -->
From Terminal, run this example from the research directory. Replace `package` and `archive` with the first and fourth columns of a default-mode row in `results/rust_d2_workspace_replay_evidence.csv`. The table's second column gives an optional binary name and its third column gives a program argument. Add `--bin NAME` to the Cargo build and run invocations for a named binary. For a program argument, append `-- ARGUMENT` after the Cargo run options. A dash in the binary column selects the default binary. A dash in the argument column means run without a program argument.

<!-- CLAIMS: C-003 -->
```sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor || exit
package=pair_2pi
archive=results/pair_2pi_rust.txt
work=$(mktemp -d) || exit
(
  set -e
  manifest="code/rust/$package/Cargo.toml"
  cargo build --manifest-path "$manifest" --release --locked --offline
  cargo run --manifest-path "$manifest" --release --locked --offline \
    > "$work/output.txt"
  cmp "$archive" "$work/output.txt"
)
```

<!-- CLAIMS: C-004 -->
This pass adds comments to compact gauge running, the neutral split-gas benchmark, finite-range and contact pairing projections, and the proper-time vacuum calculation. The shared contact-pairing library is exercised by both the continuum scalar response and transverse-current binaries. The curve modes print the archived figure data to standard output (DS-G76, DS-G77, DS-G83, DS-G84, DS-B46, DS-B47, DS-B65, DS-B66, DS-B69, DS-B70, DS-B32, DS-B33, DS-G68, DS-G69).
