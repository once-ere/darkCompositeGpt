# Foundation refresh limit provenance

<!-- CLAIMS: C-001 -->
The foundation refresh started at approximately 13:55:21 Pacific time on 10 December 2026. It reached the six-minute A5 threshold at approximately 14:01:21. The final publication check remained open. The stage stopped without publishing the staged update, and independent pairing work remained eligible to continue.

<!-- CLAIMS: C-002 -->
The last observed foundation gate reported 33 matching Markdown blocks and ledger entries. The last compilation had completed. Following reviewer edits, a synchronized checksum, final compiled provenance, and inspection of every rendered page remained pending. This is a stage limit. The build command itself was bounded to 45 seconds.

<!-- CLAIMS: C-003 -->
The command below compiled the staged foundation. The claims gate before it checked the same source against its ledger. The compile matters because the project requires a readable PDF corresponding to the exact checked Markdown and ledger.

<!-- CLAIMS: C-004 -->
~~~sh
python3 -B research/dark_spinor/code/python/claims_gate.py \
  --tex /tmp/dark-foundation-refresh.5THOLQ/model_foundation.tex \
  --ledger /tmp/dark-foundation-refresh.5THOLQ/claims_ledger.csv
gtimeout -k 5 45 pdflatex -interaction=nonstopmode -halt-on-error \
  -shell-escape -output-directory=/tmp/dark-foundation-refresh.5THOLQ \
  /tmp/dark-foundation-refresh.5THOLQ/model_foundation.tex
~~~

<!-- CLAIMS: C-005 -->
The independent reviewer verified the foundation and provenance ledgers and flagged scope and notation refinements. Its last reviewed snapshot had 33 foundation blocks and 16 provenance blocks. Those observations record the status at handoff and the reasons for retaining the last published foundation until the final check.
