# Provenance and replay for spacelike coframe and link phase refinement

<!-- CLAIMS: C-001 -->
Codex derived and calculated this entry on 11 December 2026 in darkCompositeGpt. It changes the previous damped geometry reference by conditioning each actual Lorentz pullback to be spacelike. The link law and curvature contractions use the same normalized four-dimensional phase prescription. The separately rescaled curvature and centered volume fields are tested by their finite-dimensional distributions at the declared gravitational scaling (DS-G98t, DS-B97a, DS-B97b).

<!-- CLAIMS: C-002 -->
From the repository root build and run the Cargo executable.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_spacelike_phase_refinement
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_spacelike_phase_refinement
~~~

<!-- CLAIMS: C-004 -->
From the same directory run the local Wolfram Kernel.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_spacelike_phase_refinement.wl
~~~

<!-- CLAIMS: C-006 -->
Rust integrates the conditioned angular moments with the trigonometric variable and evaluates the link variance coefficients. Wolfram integrates with the beta law and independently evaluates the chi and gamma moments. The figure uses the CSV section emitted by Rust beginning with the line z,modulus. Save that section as sl2_spacelike_phase_refinement_figure.csv beside the provided figure source and compile the latter with pdfLaTeX. Compare the [Rust replay](results/sl2_spacelike_phase_refinement_rust.txt) and [Wolfram replay](results/sl2_spacelike_phase_refinement_wolfram.txt) (DS-B97b).
