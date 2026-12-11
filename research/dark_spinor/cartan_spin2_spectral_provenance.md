# Provenance of the local ultraviolet spectral checks

<!-- CLAIMS: C-001 -->
DS-G99l computes $R^{(1)}$ for a flat Euclidean scalar curvature on transverse traceless sources. Rust builds two independent diagonal and three independent symmetric off-diagonal transverse tensors, taking $p_E$ along the fourth axis. Wolfram symbolically traces the full linearized Ricci tensor for arbitrary coefficients in that same five-dimensional space. Since the background curvature vanishes, the quadratic part of the scalar-curvature-squared term is the square of this linearized scalar. The two programs check the scalar explicitly.

<!-- CLAIMS: C-002 -->
DS-G99m defines the spin-two four-derivative form by $F(z)=[z(M^2+a z)]^{-1}$ with $z=p_E^2$, Einstein coefficient $M^2>0$, and real four-derivative coefficient $a$. Rust tests both signs of $a$, evaluates the pole residues from the derivative of the denominator, and checks the partial fraction identity at positive $z$. The spectral lower-bound test is for $a>0$. For $a<0$ the second pole is on the positive Euclidean axis. Wolfram uses symbolic residues with independent assumptions on $M^2$ and $a$ and verifies the partial fractions and inequality algebraically. The figure shows the analytic dimensionless curve $zF(z)/(1/M^2)=1/(1+a z/M^2)$ at $a>0$ with the corresponding spectral lower bound at one. [Spectral bound figure](figures/cartan_spin2_spectral_curve.pdf).

<!-- CLAIMS: C-003 -->
The interacting two-loop counterterm is cited as a literature result. The programs here compute linear curvature and propagator properties. [Goroff and Sagnotti, Nucl. Phys. B 266, 709–736](https://doi.org/10.1016/0550-3213(86)90193-8).

<!-- CLAIMS: C-004 -->
Run from the repository root with Cargo and the installed Wolfram application. Both commands print their checks in the terminal.

<!-- CLAIMS: C-005 -->
    rs=research/dark_spinor
    cargo run --release --locked --offline \
      --manifest-path "$rs/code/rust/cartan_spin2_spectral/Cargo.toml"
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script "$PWD/$rs/code/wolfram/cartan_spin2_spectral.wl"
