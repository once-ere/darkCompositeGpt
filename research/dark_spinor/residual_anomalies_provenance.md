# Provenance of the residual anomaly checks

<!-- CLAIMS: C-001 -->
The representation is taken from the compact adjoint and ordinary Lorentz coupling in the model foundation.

<!-- CLAIMS: C-002 -->
The local Wolfram kernel calculates the adjoint index and cubic traces, checks the residual weights and their sums, and multiplies the Chern character by the spin Dirac index factor through degree six (DS-G45, DS-G46). The Wolfram code and output were published at 73dad86. The independent Python implementation uses exact cross-product traces, the residual characteristic polynomial, and rational index coefficients (DS-G45, DS-G46). Its source and output were published at 73b54ac.

<!-- CLAIMS: C-003 -->
The vectorlike determinant conclusion follows analytically from the paired spectrum and a gauge-covariant spectral cutoff. There is no noncompact anomaly assertion. [Alvarez-Gaumé and Witten](https://inspirehep.net/literature/192309), [Wang, Wen, and Witten](https://arxiv.org/abs/1810.00844), and [Witten on fermion path integrals](https://arxiv.org/abs/1508.04715).

<!-- CLAIMS: C-004 -->
From the repository root on the project Mac, run

<!-- CLAIMS: C-005 -->
    python3 -B research/dark_spinor/code/python/residual_anomalies.py
    gtimeout -k 5 55 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
      -noprompt -run "Get[\"$PWD/research/dark_spinor/code/wolfram/residual_anomalies.wl\"];Exit[]"

<!-- CLAIMS: C-006 -->
The archived outputs are residual_anomalies_python.txt and residual_anomalies_wolfram.txt under research/dark_spinor/results.
