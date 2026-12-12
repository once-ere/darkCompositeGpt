# Provenance and replay for inverse coframe moments

<!-- CLAIMS: C-001 -->
Codex derived and calculated this entry on 11 December 2026 in the local darkCompositeGpt workspace. The positive time-gauge reference is used before inserting the geometry phase or any unnormalized matter determinant. The computation isolates one spatial Dirichlet coefficient and identifies the divergence near a rank-deficient spatial block (DS-G98t, DS-B98x, DS-B98z).

<!-- CLAIMS: C-002 -->
From the repository root build and run the Cargo executable.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_annealed_spatial_flux
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_annealed_spatial_flux
~~~

<!-- CLAIMS: C-004 -->
From the same directory run the local Wolfram Kernel.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_annealed_spatial_flux.wl
~~~

<!-- CLAIMS: C-006 -->
Rust integrates the two chi means and evaluates the half-normal inverse in logarithmic coordinates. Wolfram evaluates the means and exponential integral independently. Compare the [Rust replay](results/sl2_annealed_spatial_flux_rust.txt) and [Wolfram replay](results/sl2_annealed_spatial_flux_wolfram.txt) (DS-B98z).
