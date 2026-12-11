# Provenance for SL2 spin geometry and torsion

<!-- CLAIMS: C-001 -->
The gauge factor is the complex determinant-one two-by-two matrix group acting on the Hermitian matrix $X=x^0I+x^i\sigma_i$ by congruence. The Lorentz signature is $(+---)$. Rust uses a finite rational boost composed with a rotation and checks the induced vector metric. Installed Wolfram uses a different complex spin matrix and exactly tests its finite Dirac lift, the Clifford relations, the determinant and the Lorentz metric (DS-G97b).

<!-- CLAIMS: C-002 -->
The internal factor uses the real adjoint and a canonically normalized adjoint Higgs. For coupling $0.4$ and vacuum amplitude $2$, both massive vector squared masses are $0.64$. The spin and parity checks use the $J=0$ triangle relation and the Weyl-block charge conjugation and chirality matrices. They are kinematic statements before specifying interactions (DS-G97c).

<!-- CLAIMS: C-003 -->
For a normalized angular Haar factor the radial measure is $\sinh^2 r\,dr$. Rust rescales $y=\epsilon\cosh r$ and integrates the square-root endpoint in a regular coordinate. Wolfram independently obtains the exact Bessel expression $K_1(\epsilon)/\epsilon$ and the radial ball mass (DS-G97d).

<!-- CLAIMS: C-004 -->
The geometric action uses minus the commutator scalar and the minimal symmetrized Dirac kinetic term. In an orthonormal frame the contorsion has 24 independent entries. Rust constructs the Hessian of the quadratic action in the contorsion components by polarization and verifies stationarity for a timelike, a spacelike, and a mixed axial current. Wolfram differentiates the full polynomial symbolically and gives Hessian determinant $256/\kappa_{\rm grav}^{24}$ and contact coefficient $3\kappa_{\rm grav}/16$, with $\kappa_{\rm grav}=8\pi G_N>0$ (DS-G97e).

<!-- CLAIMS: C-005 -->
Run on the project computer from the repository root.

<!-- CLAIMS: C-006 -->
    base=research/dark_spinor/SL2/code
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    for calc in sl2_foundation sl2_einstein_cartan; do
      pkg="$base/rust/$calc/Cargo.toml"
      cargo build --manifest-path "$pkg" --release --locked --offline
      cargo run --quiet --manifest-path "$pkg" --release --locked --offline
      script="$base/wolfram/$calc.wl"
      "$kernel" -noprompt -script "$script"
    done

<!-- CLAIMS: C-007 -->
The two pairs of text outputs are retained in the SL2 results directory. The figure sl2\_haar\_normalization uses the radial samples from sl2\_foundation\_rust.txt (DS-G97d). The algebraic contact result assumes a classical auxiliary connection and states its boundary and sign conventions.
