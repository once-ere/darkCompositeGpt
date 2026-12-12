# Provenance and replay for heat removal in the first pair response

<!-- CLAIMS: C-001 -->
Codex derived and calculated this entry on 11 December 2026 in darkCompositeGpt. It calculates the asymptotic zero-spatial-heat derivative of the flat quartic pair response, first at matched zero-transfer constant and then at matched spatial slope. The spectral input and selected mean are held fixed. The proof of the asymptotic uses the Gaussian site variance rather than a fit (DS-B98u, DS-B97d).

<!-- CLAIMS: C-002 -->
From the repository root build and run the Cargo executable.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_spatial_heat_counterterms
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_spatial_heat_counterterms
~~~

<!-- CLAIMS: C-004 -->
From the same directory run the local Wolfram Kernel.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_spatial_heat_counterterms.wl
~~~

<!-- CLAIMS: C-006 -->
Rust uses a rescaled radial Gaussian quadrature. Wolfram computes the total spectral masses independently, uses adaptive quadrature in a rational radial map, and checks the Taylor limits algebraically. Compare the [Rust replay](results/sl2_spatial_heat_counterterms_rust.txt) and [Wolfram replay](results/sl2_spatial_heat_counterterms_wolfram.txt) (DS-B97d).
