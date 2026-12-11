# Provenance of the finite-transfer Yukawa screening calculation

<!-- CLAIMS: C-001 -->
DS-B74 fixes the zero-temperature paired profile with mass $m_f=3$, chemical potential $\mu_R=0.7356548841607255$ and Yukawa parameters $(g_j^2,M_j)=(4.2,1),(0.15,0.5)$. The transverse Hamiltonian is minimally coupled to its number field and the prescribed bilocal gap is multiplied by the two straight Wilson phases from the center to the endpoints. The double Wilson insertion is checked by explicit integration and by reduction to its triangular weights. The two-component spectral vertex is cross-checked by multiplying real Bogoliubov eigenvectors with the Nambu insertion matrix. The frequency loop is evaluated analytically and the number and polarization quadratures cover the whole momentum domain (DS-B71, DS-B72, DS-B73, DS-B74).

<!-- CLAIMS: C-002 -->
Rust calculates the gap and radial derivatives on two mapped intervals. It interpolates the tabulated derivatives below radius 30 and integrates the derivatives directly beyond that radius. Wolfram independently uses Gauss–Legendre grids for the gap and all response integrals and higher-order interpolation on its own radial profile. The main comparison uses $q=0.8$, imaginary-frequency magnitude $\Omega=0.6$, propagation speed $c_T=4$, and squared probe charge $e_d^2=0.15$ (DS-B74).

<!-- CLAIMS: C-003 -->
Run from the repository root. Both programs print the results used for the numerical comparison.

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    pkg="$rs/code/rust/continuum_yukawa_gap/Cargo.toml"
    cargo run --release --locked --offline --manifest-path "$pkg" -- --screen-transverse
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script "$PWD/$rs/code/wolfram/continuum_yukawa_transverse.wl"

<!-- CLAIMS: C-005 -->
The figure selects the highest-resolution Rust rows with static probe frequency. Its two curves show the effective transverse kernel and the change due to the two Wilson insertions (DS-B74).

<!-- CLAIMS: C-006 -->
    awk -F, 'NR==1 || ($1==384 && $5==0)' \
      research/dark_spinor/results/continuum_yukawa_transverse_rust.csv
