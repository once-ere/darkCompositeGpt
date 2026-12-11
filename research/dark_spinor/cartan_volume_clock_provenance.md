# Provenance of the reduced volume-clock calculation

<!-- CLAIMS: C-001 -->
DS-G99p uses a vacuum homogeneous Bianchi I sector with positive cosmological term. Here $\alpha$ is log scale, $\beta_+,\beta_-$ are shear-space coordinates, and $p_+,p_-$ are their momenta. The reduced Hamiltonian is the positive frequency $\sqrt{p_+^2+p_-^2+\lambda e^{6\alpha}}$ on the expanding constraint sheet. Installed Wolfram verifies the extrinsic-curvature contraction, constraint-root measure, Gaussian tail, and direct interval phase quadrature. Rust instead evaluates the phase from its analytic primitive with $y=e^{3\alpha}$ at $\lambda=1$, then integrates the momentum overlap with Simpson quadrature. It tests both finite intervals $0\le|p|\le P$ and the mapped unbounded radial interval. The measured norm retains the original normalized Gaussian without renormalizing after projection. The figure traces the exact squared omitted norm $\exp(-P^2)$ (DS-G99p).

<!-- CLAIMS: C-002 -->
Run the independent calculations from the repository root. The source emits the numerical residual for the exact composition identity and the cutoff checks to standard output.

<!-- CLAIMS: C-003 -->
    rs=research/dark_spinor
    pkg="$rs/code/rust/cartan_volume_clock/Cargo.toml"
    cargo build --release --locked --offline --manifest-path "$pkg"
    cargo run --release --locked --offline --manifest-path "$pkg"
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script "$PWD/$rs/code/wolfram/cartan_volume_clock.wl"
