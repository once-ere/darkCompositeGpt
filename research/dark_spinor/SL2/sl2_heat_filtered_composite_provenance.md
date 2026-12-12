# Provenance and replay for the heat-filtered pair composite

<!-- CLAIMS: C-001 -->
Codex derived and calculated this entry on 11 December 2026 in the local darkCompositeGpt workspace. It starts from the flat positive matched covariances and replaces the local square by a two-input product chosen to keep its constant-input multiplier exactly one. The cutoff used in the existence statement is the field momentum cutoff. The positive heat time remains a parameter of the operator (DS-B98l, DS-B98n).

<!-- CLAIMS: C-002 -->
From the repository root build and run the Cargo executable.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_heat_filtered_composite
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_heat_filtered_composite
~~~

<!-- CLAIMS: C-004 -->
Independently run the local Wolfram Kernel from the repository root.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_heat_filtered_composite.wl
~~~

<!-- CLAIMS: C-006 -->
Rust uses hyperbolic radial quadrature and compares two quadrature orders. Wolfram verifies the linearization algebraically and uses a distinct rational compactification of the radial half-line. Compare the [Rust replay](results/sl2_heat_filtered_composite_rust.txt) and [Wolfram replay](results/sl2_heat_filtered_composite_wolfram.txt). The convergence argument uses a Gaussian squared-kernel norm with the spectral measures held fixed (DS-B98n).

<!-- CLAIMS: C-007 -->
To regenerate the figure, run the Cargo command above from the repository root and extract the two-column data beginning with the CSV heading. Save the data beside the TeX source as sl2_heat_filtered_composite_figure.csv and compile sl2_heat_filtered_composite_figure.tex with pdfLaTeX in that directory. The reversed logarithmic axis follows decreasing heat time (DS-B98n).
