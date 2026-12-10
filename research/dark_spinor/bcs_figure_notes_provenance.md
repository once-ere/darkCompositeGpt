# BCS figure provenance and reproduction

<!-- CLAIMS: C-001 -->
On 10 December 2026 the native Wolfram graphics route stalled before returning any graphics. The replacement kernel program writes plain numerical tables directly. PGFPlots builds vector PDFs from those tables, and Poppler renders the PNG copies. The two PDFs and raster previews were inspected visually.

<!-- CLAIMS: C-002 -->
Source, plotted tables, PDFs, PNGs, and full run output are on main at 24fba6c. To reproduce them on the project Mac, run this command from the repository root. It uses the kernel inside the installed Wolfram app, Python 3, GNU timeout, TeX Live with PGFPlots, and Poppler.

<!-- CLAIMS: C-003 -->
```sh
./research/dark_spinor/code/figures/build_bcs_figures.sh
```

<!-- CLAIMS: C-004 -->
Check DS-F01 compares all 191 gap rows with the dimensionless stationary shell formula. Check DS-F02 compares all 162 potential rows, including the inserted stationary point, with the closed shell energy expression. The Python implementation uses stable arithmetic near zero. This is an independent implementation of the same inputs and formulas. The input assumptions remain the constant-density, constant-gap shell and the illustrative coupling of one half for the potential curve and the marked gap point.

<!-- CLAIMS: C-005 -->
The PDFs show axes in dimensionless units. A solid curve, filled point, and dashed zero reference distinguish the plotted elements in black and white. The source uses a temporary directory, checks both tables, renders both plots, and then updates the deliverables. The Wolfram sampling tables and Python validation output are retained alongside the PDFs.
