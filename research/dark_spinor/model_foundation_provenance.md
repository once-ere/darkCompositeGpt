# Model-foundation document: provenance and build record

<!-- CLAIMS: PV-001 -->
**Prepared:** 10 December 2026. **Artifact:** *Dark-Spinor Model: Definitions, Checks, and Limits*, six-page PDF, SHA-256 `c5fa493f72005c01c0d10bf5b801b9d80898c0adc848fe7b0e43e8c295a260ee`.

## Purpose and boundary

<!-- CLAIMS: PV-002 -->
This record documents the source material, computed checks, stated assumptions, editorial corrections, and build steps for the model-foundation document. It does not claim a complete quantum-gravity model, a cosmological solution, an independently reviewed manuscript, or a viable dark-matter or dark-energy prediction.

<!-- CLAIMS: PV-003 -->
The document defines a proposed dark field and records the calculations already represented by check IDs `DS-G01`–`DS-G10`, `DS-B01`, and `L-D01`–`L-D09`. The full noncompact gauge sector, interacting spinor stress tensor, squared Dirac operator, bound-state spectrum, relic abundance, and observational cosmology remain uncomputed.

## Inputs and provenance

<!-- CLAIMS: PV-004 -->
The content follows the user's project brief and the repository's hard rules. The M31 coordinate and representation conventions are taken from the supplied project context. The Lord sign and trace corrections refer to the checked Section 4 audit of E. A. Lord, “General relativity from gauge invariance,” *Proceedings of the Cambridge Philosophical Society* **69**, 423–442 (1971), DOI `10.1017/S0305004100046862`.

<!-- CLAIMS: PV-005 -->
The algebraic and benchmark statements cite the Python model-check source, the Rust `dark_spinor_checks` Cargo package, and the Wolfram model-check source. Their retained outputs are the Python, Rust, and Wolfram model-check result files. The Lord audit output is also retained. The calculations were not rerun during this layout-only revision; the listed source and result artifacts provide their provenance.

## What was corrected

<!-- CLAIMS: PV-006 -->
The prior PDF had two three-column Markdown tables whose text ran beyond the right page edge. They were replaced by wrapped reference and claim lists. Manual numerals were removed from subsection headings because LaTeX already numbers headings, which had produced duplicate forms such as “1.1 1. M31.” The anomaly paragraph's sentence break after the adjoint index was corrected to a comma. These edits improve readability and do not change a model equation or numerical result.

<!-- CLAIMS: PV-007 -->
The revised source retains an explicit claims ledger. A CSV ledger now records each of the 26 non-heading content blocks and its status (`computed`, `cited`, or `assumed`). Hidden `CLAIMS` annotations connect source blocks to those rows. `code/python/claims_gate.py` checks that every non-heading block has a ledger row, that each row reproduces its annotated source block, that statuses are allowed, and that check IDs cited in a block appear in its ledger entry.

<!-- CLAIMS: PV-008 -->
The gate is a traceability check, not a proof of physics or a semantic reviewer: it cannot discover a claim that an author failed to identify or classify. No separate reviewer performed the required independent audit. The PDF therefore makes no independent-audit claim.

## Build and inspection record

<!-- CLAIMS: PV-009 -->
Before each LaTeX pass, the gate was run with:

<!-- CLAIMS: PV-010 -->
```text
python3 research/dark_spinor/code/python/claims_gate.py --tex research/dark_spinor/model_foundation.tex --ledger research/dark_spinor/claims_ledger.csv
```

<!-- CLAIMS: PV-011 -->
It reported `CLAIMS GATE PASS: 26 Markdown claim blocks; 26 ledger entries.` The document was compiled twice with:

<!-- CLAIMS: PV-012 -->
```text
pdflatex -interaction=nonstopmode -halt-on-error -shell-escape -output-directory=research/dark_spinor research/dark_spinor/model_foundation.tex
```

<!-- CLAIMS: PV-013 -->
The resulting PDF has six US-letter pages and is 339,435 bytes. All six pages were rendered at 110 dpi and inspected. The reference and claim lists remain within the page width; no content is clipped. The HTML claim annotations do not appear in extracted PDF text. TeX reports one 0.69-point overfull line in the Xue bibliography entry; visual inspection shows no clipped characters. The PDF SHA-256 is recorded above.

## Interpretation limits

<!-- CLAIMS: PV-014 -->
The `computed` label means the corresponding check ID exists in the listed program outputs; it does not mean every statement in the document has been independently rederived. The weak-coupling gap benchmark is dimensionless and illustrative. Assumed finite-density, mean-field, torsion-free, and canonical-composite-scalar choices are not observational inputs or derived properties of the full theory. Candidate stability and cosmological viability remain unresolved.

<!-- CLAIMS: PV-015 -->
The comparison section is bibliographic. The supplied PDF named *An Automatic Invisible Axion In The SUSY Preon Model* is not Kim's 1985 paper. No open full text of Kim's article was available in the project work, and the document does not claim it was downloaded.
