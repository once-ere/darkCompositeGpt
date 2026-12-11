# Provenance of the Einstein–Cartan pairing contribution

<!-- CLAIMS: C-001 -->
The curvature, metric, and Dirac conventions follow the project's Lord supplement. The new assumption is an independent metric-compatible connection for the minimal Einstein–Cartan action. The conventional axial–axial interaction has a literature comparison in the no-Holst, minimal Dirac limit. [Freidel, Minic, and Takeuchi, Phys. Rev. D 72, 104002](https://arxiv.org/abs/hep-th/0507253).

<!-- CLAIMS: C-002 -->
The local Wolfram kernel expands the curvature quadratic in all 24 contorsion variables, checks the axial gamma-matrix contraction and each stationarity equation, diagonalizes the Pauli two-spin matrix, and evaluates the ratio against the DS-B04 exchange benchmark (DS-G47, DS-G48, DS-G49). This is an algebraic elimination at tree level. The checked source and output were published at 8f55653. The archived output is research/dark_spinor/results/dirac_torsion_pairing_wolfram.txt.

<!-- CLAIMS: C-003 -->
From the repository root on the project Mac, run

<!-- CLAIMS: C-004 -->
    gtimeout -k 5 55 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
      -noprompt -run "Get[\"$PWD/research/dark_spinor/code/wolfram/dirac_torsion_pairing.wl\"];Exit[]"
