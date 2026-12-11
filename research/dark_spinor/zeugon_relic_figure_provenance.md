# Provenance of the zeugon abundance figure

<!-- CLAIMS: C-001 -->
The baseline and Coulomb treatments are recorded at 4610d72 and 83a7bc5. The graph uses the established CVODE solver in the Rust package with the same fixed thermal inputs at each of 17 masses. The local Wolfram kernel checks both tabulated trends and that the reference crossing is bracketed by the neighboring grid masses in each case. The figure dots use the previously cross-verified roots (DS-G41, DS-G50, DS-G51). The checked code, data, and figure were published at bf0647d. The rebuild script at dda5d4c checks the staged samples before replacing the archived figure and table. A PGFPlots source renders the archived CSV without further physical calculations.

<!-- CLAIMS: C-002 -->
From the repository root on the project Mac, run

<!-- CLAIMS: C-003 -->
    bash research/dark_spinor/code/figures/build_zeugon_relic_figure.sh

<!-- CLAIMS: C-004 -->
The PDF, PNG, and CSV are in research/dark_spinor/figures. The archive also contains the Wolfram validation output in research/dark_spinor/results.
