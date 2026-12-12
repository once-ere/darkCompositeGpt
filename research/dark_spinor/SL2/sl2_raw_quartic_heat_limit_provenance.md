# Provenance and replay for the raw quartic when spatial heat is removed

<!-- CLAIMS: C-001 -->
Codex derived and calculated this entry on 11 December 2026 in darkCompositeGpt. It concerns the unrenormalized positive spatially smoothed quartic law over the matched Gaussian pair covariance. The analysis treats mesh and heat time jointly, estimates concentration of the Gaussian action, and distinguishes the normalization outcome in two ranges of the bare coupling (DS-B98t, DS-B97c, DS-B97h).

<!-- CLAIMS: C-002 -->
From the repository root build and run the Cargo calculation.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_raw_quartic_heat_limit
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_raw_quartic_heat_limit
~~~

<!-- CLAIMS: C-004 -->
From the same directory run the local Wolfram Kernel.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_raw_quartic_heat_limit.wl
~~~

<!-- CLAIMS: C-006 -->
Rust integrates the spatial Brillouin cube with Gauss quadrature and sums the full retained lattices for several paths. Wolfram checks the temporal average analytically, resolves the origin by partitioning the spatial octant according to its largest coordinate, and replays a finite lattice. See the [Rust replay](results/sl2_raw_quartic_heat_limit_rust.txt) and [Wolfram replay](results/sl2_raw_quartic_heat_limit_wolfram.txt) (DS-B97h).
