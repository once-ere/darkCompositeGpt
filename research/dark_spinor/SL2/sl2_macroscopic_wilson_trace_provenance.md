# Provenance and replay for fixed-size Wilson loops

<!-- CLAIMS: C-001 -->
Codex derived and calculated the loop result in darkCompositeGpt on 11 December 2026. It uses compact rotation invariance to decompose the logarithm of the length of a transported spinor into independent norm increments. The trace law follows by bounding the difference between the logarithms of trace magnitude and transported length. The phase normalization enters through the bound proportional to the number of links times the square of the mesh spacing. The conclusion applies to closed loops with distinct links when this bound tends to zero (DS-B97b, DS-B97j, DS-B97l).

<!-- CLAIMS: C-002 -->
From the repository root, compile and run this Cargo target.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_macroscopic_wilson_trace
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_macroscopic_wilson_trace
~~~

<!-- CLAIMS: C-004 -->
Run the independent check with the local Wolfram Kernel.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_macroscopic_wilson_trace.wl
~~~

<!-- CLAIMS: C-006 -->
Both programs integrate the conditional logarithmic moments exactly over the uniform squared projection. Rust performs panel quadrature after removing the square-root endpoint in the radial density and compares two quadrature orders. Wolfram integrates natively in the radial variable and verifies the zero-damping cumulants by symbolic differentiation of the logarithmic moment generating function. The replay files record the [Rust values](results/sl2_macroscopic_wilson_trace_rust.txt) and [Wolfram values](results/sl2_macroscopic_wilson_trace_wolfram.txt). The Gaussian concentration statement and the obstruction to scalar trace renormalization follow from the written bounds and triangular-array argument (DS-B97l).
