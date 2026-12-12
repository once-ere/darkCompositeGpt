# Provenance and replay for joint lattice Hartree refinement

<!-- CLAIMS: C-001 -->
Codex derived and calculated the simultaneous mesh and spatial heat limit in darkCompositeGpt on 11 December 2026. The calculation uses a fixed translation-invariant four-dimensional lattice and a Gaussian pair closure. Its two spatial matching conditions subtract the constant and the first derivative in squared spatial momentum from the inverse correction. Bounding the lattice sine symbol on its Brillouin interval gives a common contraction estimate valid on both the lattice-dominated and heat-dominated paths (DS-B97i, DS-B97m).

<!-- CLAIMS: C-002 -->
From the repository root compile and run the Cargo executable.

<!-- CLAIMS: C-003 -->
~~~bash
cargo build --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_lattice_matched_hartree
cargo run --offline --locked --release --manifest-path research/dark_spinor/SL2/code/rust/sl2_temporal_gap_response/Cargo.toml --bin sl2_lattice_matched_hartree
~~~

<!-- CLAIMS: C-004 -->
From the same directory run the independent check using the local Wolfram Kernel.

<!-- CLAIMS: C-005 -->
~~~bash
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script research/dark_spinor/SL2/code/wolfram/sl2_lattice_matched_hartree.wl
~~~

<!-- CLAIMS: C-006 -->
Rust integrates the temporal variable analytically and uses cube-sector quadrature at fixed lattice scaling. In each sector the largest momentum is the radial coordinate and the other two are fractions of it. Wolfram independently checks the zero-heat endpoint with a Schwinger integral. For the inverse squared sine symbol this uses $1/A=\int_0^\infty e^{-tA}\,dt$ and the angular average $e^{-2t}I_0(2t)$ in each of the four directions, where $I_0$ is the modified Bessel function of order zero. The heat-dominated endpoint in both programs uses radial integration after the temporal integral. Compare the [Rust replay](results/sl2_lattice_matched_hartree_rust.txt) and the [Wolfram replay](results/sl2_lattice_matched_hartree_wolfram.txt) (DS-B97m).
