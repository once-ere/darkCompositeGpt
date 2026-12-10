# Provenance: project hard-rules update

## Purpose and scope

This record identifies the project instructions that were added or clarified for the dark-spinor work. The hard-rules document is a standing project instruction sheet, not a physics result. This update records the user's fixed Wolfram application restriction, correct Cargo packaging for Rust work, Lord Section 4 errata, and direct-to-main publishing rule.

## Recorded requirements

### Lord Section 4 convention corrections

For an active spinor transformation \(\psi'=S\psi\) and derivative \(D_a=d_a-\Gamma_a\), covariance requires
\[
\Gamma'_a=S\Gamma_aS^{-1}+(d_aS)S^{-1}
=S\Gamma_aS^{-1}-S(d_aS^{-1}).
\]
The printed plus-derivative term \(+S(d_aS^{-1})\) fails under those conventions and leaves residual \(2(d_aS)\psi\). For four-component Dirac matrices with \(\operatorname{tr}(\gamma^a\gamma_b)=4\delta^a{}_b\), the frame-connection coefficient recovered from Lord's defining equation uses \(1/4\), not \(1/2\):
\[
C_{ba}{}^e=\frac14\operatorname{tr}\!\left[(d_a\gamma_b-[\Gamma_a,\gamma_b])\gamma^e\right].
\]
Any decomposition into Lord's auxiliary field still requires its explicit \(\gamma^{bc}\) normalization. Equations not individually audited remain NOT COMPUTED.

### Cargo packaging requirement

Every Rust calculation must be a valid Cargo package with its own `Cargo.toml`, standard `src/main.rs` or `src/bin/` layout, explicit `cargo build` and `cargo run` instructions, and retained run output. Standalone Rust source alone is insufficient.

### Publishing requirement supplied by the owner

Publish directly to `main` at `https://github.com/once-ere/darkCompositeGpt.git`. Do not use another branch, compare page, or pull request unless the owner changes this instruction. `push_to_main.sh` must publish immediately and repeat every 60 seconds by default; `--once` means one publish. `auto_push_every_60s.sh` is a launcher for the same loop. Keep unrelated local files and deletions out, preserve existing destination content, and do not force-push.

## Source and verification

The Lord corrections were derived from the stated spinor and derivative conventions and checked by the Wolfram program `lord_audit.wl`; the output records `L-D01` through `L-D09` and the as-printed failures `L-F01` and `L-F02`. The Cargo package at `research/dark_spinor/code/rust/dark_spinor_checks` was built and run through Cargo, with output retained. The main publishing script was run successfully and the destination refs were checked with `git ls-remote`; the latest verified destination head at the time of this record was `831d9fe`.

The hard-rules TeX was rebuilt into a four-page PDF. The output was rendered and visually inspected. The publishing scripts were adjusted to make the main publisher repeat by default and provide an explicit `--once` option. No new physics claim is introduced by this instruction update. This record does not claim an independent reviewer; one was not available during authoring.

## Limits

Only the equations explicitly identified above are corrections supported by the present audit. This update does not imply that all of Lord's Section 4, Section 5, or the proposed quantum-gravity model has been completed.
