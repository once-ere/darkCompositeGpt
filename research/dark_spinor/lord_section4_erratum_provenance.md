# Provenance: Lord Section 4 erratum

## Output and purpose

This record documents how `lord_section4_erratum.md`, `.tex`, and `.pdf` were prepared. The erratum isolates two formulas that fail under the conventions explicitly used by the project and records their tested corrections. It does not certify the rest of Lord's Section 4.

## Inputs

1. User's project brief at `/Users/nsh/.codex/attachments/03227b6c-5e2a-4aab-9d98-32c370033100/Pasted text.txt`.
2. `/Users/nsh/Developer/github/darkCompositeGpt/context_M31.md`, especially M31 Definition 7.1 and the Clifford/field conventions.
3. `/Users/nsh/Developer/github/darkCompositeGpt/General relativity from gauge invariance.pdf`, E. A. Lord (1971). Its SHA-256 was computed as `c928b11e5721bb37093f9b19b19e8e9d4a743fcd3f8f4779e804845fcaff2275`, matching the value supplied in the brief. Printed pages 433–438 were rendered; pages 434–437 were reread for the cited equations.
4. `NEW HARD RULES.md` and `NEW HARD RULES.tex`; the project instructions were appended with the corrected conventions and the new Cargo requirement. Existing user edits were preserved.

The other failed project directories were not accessed.

## Program and checks

Source: `research/dark_spinor/code/wolfram/lord_audit.wl`  
Application executable: `/Applications/Wolfram.app/Contents/MacOS/WolframKernel`  
Output: `research/dark_spinor/results/lord_audit_wolfram.txt`

Command used:

```text
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -run 'Get["/Users/nsh/Developer/github/darkCompositeGpt/research/dark_spinor/code/wolfram/lord_audit.wl"]; Exit[]'
```

`L-D01`–`L-D04` check the exact four-component Clifford algebra, trace, charge-conjugation antisymmetry, and parity transformation. `L-D05` uses the exact witness (q=3) to show that Lord's printed one-half trace gives 6 where the coefficient is 3. `L-D09` reconstructs all four vector coefficients using the one-quarter trace projector. `L-D06` checks the nonzero residual left by the printed connection transformation; `L-D07` checks covariance with the corrected transformation. `L-D08` checks the charge-conjugation bilinear under the selected z-boost representation. `L-F01` and `L-F02` are report labels for formulas that fail as printed; the Wolfram program exits successfully because these failures are the findings being recorded, not failed software execution.

The raw output was read after execution. No ODE solver was required. No new numerical claim was produced outside the installed Wolfram application. The separate Rust algebra/BCS calculation was converted to a Cargo package, then built and run with `cargo run --release --manifest-path research/dark_spinor/code/rust/dark_spinor_checks/Cargo.toml`; its output is retained in `results/model_checks_rust.txt`.

## Derivation

For (D_a=d_a-Gamma_a), (psi'=Spsi), covariance (D'_apsi'=S D_apsi) fixes (Gamma'_a=SGamma_aS^{-1}+(d_aS)S^{-1}). The printed (+S(d_aS^{-1})) is its negative derivative contribution because (S(d_aS^{-1})=-(d_aS)S^{-1}); substitution leaves (2(d_aS)psi).

From (d_agamma_b-[Gamma_a,gamma_b]-C_{ba}{}^egamma_e=0), multiply by (gamma^f), take the four-component trace, and use (operatorname{tr}(gamma_egamma^f)=4delta_e{}^f). The resulting coefficient is the one-quarter trace in the erratum. The reduction of the commutator part using Lord's auxiliary tensor was not implemented or claimed.

## Document and instruction edits

- The erratum has matching Markdown and LaTeX sources and a compiled PDF.
- A claims ledger is included in the erratum itself. Every listed status is `computed`, `cited`, or `assumed`.
- `NEW HARD RULES.md` and `.tex` now preserve the corrected Lord conventions and require a line-by-line status table before claiming the full Section 4 audit is complete.
- The same instruction update requires each Rust calculation to be a Cargo package with `Cargo.toml`, `src/main.rs` or `src/bin/`, Cargo build/run instructions, and retained output.

## Build and visual review

The Markdown/LaTeX pair was authored directly so the displayed conventions and equations could be checked. PDFs were compiled with `pdflatex` using halt-on-error. The output pages were rendered to PNG and inspected for clipping, table overflow, unreadable symbols, or missing pages.

## Limits and status

The complete check of Lord equations (4-1)–(4-51), a complete Section 5 check, the reduction of the commutator term in corrected Eq. (C4.20), and an independent external audit remain not computed. This provenance and erratum do not imply otherwise. The configured `origin` URL does not match the project repository; publication is directed to the URL explicitly supplied by the user. This report omits its own commit hash to avoid self-referential provenance; the containing commit can be identified from the Git path history.
