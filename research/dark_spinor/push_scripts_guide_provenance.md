# Provenance: GitHub publishing guide

## Artifact and purpose

This provenance record documents `push_scripts_guide.md`, the companion TeX/PDF guide, and the two publishing paths described there. The guide is intended for a reader unfamiliar with Git and explains exactly how to publish this project's dark-spinor files to the `main` branch of `https://github.com/once-ere/darkCompositeGpt.git`.

## Inputs examined

- `/Users/nsh/Developer/github/darkCompositeGpt/push_to_main.sh`
- `/Users/nsh/Developer/github/darkCompositeGpt/auto_push_every_60s.sh`
- `/Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/auto_push_every_60s.sh`
- `NEW HARD RULES.md`, `NEW HARD RULES.tex`, and `NEW HARD RULES.pdf`
- The destination repository's live `main` and `codex/dark-spinor-research` refs, read with `git ls-remote`.
- The actual output from running `push_to_main.sh` on 10 December 2026.

## Observed repository state

Before the main-branch publish, the destination's `main` was at `09da366` and contained only `LICENSE`. The research branch was at `288516b`. The initial direct-to-main publish created commit `c1942e7`; inspection showed it had also copied Cargo's generated `target` cache. The publisher was corrected to omit that generated cache and to preserve the Rust package's `.gitignore`. The cleanup publish created `0a5613e`, deleted those generated build artifacts from `main`, and retained the source files. A live `git ls-remote` then reported `0a5613ea24337e2316e2cde10d42adbba6f434da` as the main head and `288516be42a75557df66e41d1843548c3827c850` as the research-branch head.

## Script behavior recorded

`push_to_main.sh` reads the source files from this working folder, clones the specified destination's latest `main` into a temporary directory, overlays the dark-spinor package and rules, commits the resulting scoped change in that clone, and pushes its commit to `refs/heads/main`. By default it repeats this cycle immediately and every 60 seconds until stopped with Control-C; `--once` runs a single cycle. It does not use the source checkout's configured `origin`, change its current branch, or force-push. It skips macOS `.DS_Store`, Cargo `target` directories, generated LaTeX temporary files, and the unrelated copied ignore file at the top of `research/dark_spinor`, while retaining the Cargo package's own `.gitignore`. It retries after fetching a concurrent main update and stops if it cannot rebase cleanly.

The root `auto_push_every_60s.sh` and nested `research/dark_spinor/auto_push_every_60s.sh` are compatibility launchers for the same main publisher. Both target `main`; the old research branch is historical only.

## Document preparation and checking

The Markdown and TeX files were authored as matching versions of the same instructions. The guide distinguishes the one-time and repeating scripts, gives exact Terminal commands, describes the output expected after success, explains what to inspect on GitHub, clarifies why a pull request is unnecessary after a direct main push, and gives recovery steps. The TeX source is compiled locally to PDF. The final PDF is rendered and visually inspected for missing text, clipping, and legibility.

The one-time mode completed successfully in multiple publishes during this task: first to create the main-branch package, then to remove generated Cargo build output, and later to publish the guide. The repeating loop is intentionally not left running. The new default-loop behavior is described from source inspection; it is not represented as an observed long-running session.

## Limits and audit status

This record describes the scripts and repository state observed on 10 December 2026. It is not a guarantee about future GitHub permissions, branch protection, network availability, or repository changes. The script's safe behavior on the observed main branch follows from its explicit URL, isolated temporary clone, scoped copy, and non-force push. A separate independent-reader audit was not performed; no claim of independent review is made.
