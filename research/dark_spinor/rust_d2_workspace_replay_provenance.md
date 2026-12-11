# Provenance of the standalone Rust package repair and replay

<!-- CLAIMS: C-001 -->
On 11 December 2026, Codex added mathematical and numerical comments to 13 Rust sources in the local project. The Git diff introducing this record shows the comments and the 11 manifest changes. The first replay hit an invalid parent Cargo manifest during workspace discovery. The affected legacy packages had no local workspace declaration. Adding `[workspace]` to each affected package was sufficient. The diagnostic and tool versions are recorded in the workspace toolchain record. The parent manifest was preserved.

<!-- CLAIMS: C-002 -->
Cargo built all binary targets of the 11 repaired packages with locked offline release settings. The verification inspected `cargo metadata --no-deps` for each repaired package and checked that its workspace root was the package directory itself. The per-package build and metadata results are recorded in the standalone build table in `results`.

<!-- CLAIMS: C-003 -->
Nineteen executions using `rustc 1.100.1` matched the archived output bytes, including five curve modes. The replay evidence CSV in `results` records the manifest directory, binary and optional argument, source revision, check IDs, and matching SHA-256 digests (DS-G76, DS-G77, DS-G83, DS-G84, DS-B46, DS-B47, DS-B65, DS-B66, DS-B69, DS-B70, DS-B32, DS-B33, DS-G66, DS-G67, DS-G68, DS-G69, DS-B21, DS-B18, DS-B19, DS-B09, DS-B10, DS-B22, DS-B23, DS-B15, DS-B16, DS-B13, DS-B14).

## Repeat the workspace check

<!-- CLAIMS: C-004 -->
The metadata output includes a field named `workspace_root`. For this example its path ends at the selected package directory.

<!-- CLAIMS: C-005 -->
```sh
cd /Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor || exit
manifest=code/rust/pair_2pi/Cargo.toml
cargo metadata --manifest-path "$manifest" --format-version 1 \
  --no-deps --locked --offline &&
  cargo build --manifest-path "$manifest" --bins --release --locked --offline
```
