# Provenance of the causal projected dynamical gap calculation

<!-- CLAIMS: C-001 -->
The two-orbital model puts the frequency dependence in a Hermitian auxiliary pole and couples both orbitals to the same longitudinal probe. Eliminating the auxiliary orbital by a Schur complement produces the physical self-energy and its amputated density vertex. The auxiliary resolvent identity $G_b(z_-)-G_b(z_+)=(z_+-z_-)G_b(z_+)G_b(z_-)$ yields the corresponding Ward identity. This is a projected response calculation with a prescribed screened pairing functional. The Baym–Kadanoff construction is background for the separate microscopic functional-derivative problem. [Baym and Kadanoff, 1961](https://doi.org/10.1103/PhysRev.124.287). (DS-B54, DS-B55, DS-B56.)

<!-- CLAIMS: C-002 -->
Rust solves the projected gap by bracketing and diagonalizes each real four-by-four Hamiltonian. It computes imaginary-frequency screening and the retarded spectral sum from the same transitions. Wolfram independently recomputes the eigensystem, checks the gap residual within $5.0\times10^{-6}$ on its separate grid, and tests the amputated vertex for complex frequencies. Its independent retarded polarization agrees with the Rust retarded probe to about $1.3\times10^{-5}$ in absolute units. The projected closure is at 75b82b9 and the retarded continuation at 16f8550 (DS-B54, DS-B55, DS-B56, DS-B57).

<!-- CLAIMS: C-003 -->
Run from the repository root. Append -- --curve to the Rust command for the imaginary-frequency probes or -- --retarded-curve for the retarded screening at the stated imaginary width. The two generated CSVs supply the curves (DS-B54, DS-B55, DS-B56, DS-B57).

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    manifest="$rs/code/rust/mixed_pair_imbalance/Cargo.toml"
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin causal_projected_gap
    wl=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$wl" -noprompt -script "$PWD/$rs/code/wolfram/causal_projected_gap.wl"
