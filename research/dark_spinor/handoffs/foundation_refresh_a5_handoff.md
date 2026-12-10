# A5 handoff for the foundation refresh

<!-- CLAIMS: C-001 -->
The model foundation refresh reached the 360-second stage limit on 10 December 2026 Pacific time after source edits, claims checks, LaTeX compilation and independent review. The edited foundation and its provenance are staged in the local directory /tmp/dark-foundation-refresh.5THOLQ. The later source changes need a synchronized provenance checksum and a final visual check of every page before publication.

<!-- CLAIMS: C-002 -->
The old foundation remains on main, alongside the independently published research notes. The separate reduced 2PI code and passing results are on main at 6baa8ef. Those code results are independent of the foundation publication.

<!-- CLAIMS: C-003 -->
The staged foundation incorporates the kinematic residual group, the constant Yang–Mills kinetic-sign obstruction, the equal-mass opposite-parity pair candidate, the projected frequency and spatial kernels, and the two torsion-free backgrounds. Its revised comparison uses the massive-exchange-only benchmark for the phase speed and amplitude edge. The staged source uses a positive source magnitude for the restricted Legendre calculation and clarifies the Hubbard–Stratonovich identity for the mixed pair. Remaining wording work concerns which dynamical connections enter the matter action and the independent normalization assumed for the canonical cosmological scalar.

<!-- CLAIMS: C-004 -->
Before publishing, regenerate the SHA-256 in model_foundation_provenance.md and its TeX and CSV companions from the final model_foundation.pdf. Run the claims gate on each pair, compile both PDFs, and render and inspect each page. The staged claims use `claims_ledger.csv` for the foundation itself and `model_foundation_provenance_claims.csv` for its provenance. Copy only the completed foundation, provenance, and ledger files to the research package, then run `./push_to_main.sh --once` from the repository root.

<!-- CLAIMS: C-005 -->
If the local staging directory is gone, reconstruct from main by following the derivation and commit references for the kinematic spin group, pair parity, compact dark gauge interaction, normal-state screening, phase-gradient action, and Dirac geometry. Keep the calculation limits visible in the rebuilt foundation.
