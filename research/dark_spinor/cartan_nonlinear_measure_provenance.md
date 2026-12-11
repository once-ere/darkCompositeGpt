# Provenance of the nonlinear Cartan measure test

<!-- CLAIMS: C-001 -->
DS-G99n computes the exact derivative of the spatial area $B_i=e_j\wedge e_k-f_j\wedge f_k$ in a Lorentz internal-bivector basis, where $(i,j,k)$ is cyclic and $e_i,f_i$ each have four real components. In the Rust calculation a unit change of one component gives an exact derivative because each polynomial is affine in any one component. The rank uses fraction-free integer elimination. Installed Wolfram differentiates symbolically and independently computes the area-map and kinetic two-form ranks. The rank jump concerns the off-shell kinetic map before field constraints (DS-G99n).

<!-- CLAIMS: C-002 -->
DS-G99o retains the curvature-dependent algebraic term for the auxiliary real matrix $F$, namely $2A_f[(\operatorname{tr}F)^2-\operatorname{tr}(F^2)]+24\det F$ for isotropic coefficient $A_f$. Installed Wolfram checks the zero solution and its exact Hessian determinant. It independently contracts the area map with arbitrary spatial curvature variables to check the pullback at $f=0$. The earlier DS-G90 test supplies the grading block and stationary branch. The quadratic second-class result DS-G99g is used only at the regular branch. The reduced measure prescription assumes a local gauge chart and boundary conditions for the resulting Einstein–Cartan effective theory (DS-G90, DS-G99g, DS-G99o).

<!-- CLAIMS: C-003 -->
Run from the repository root. The first command builds the Rust calculation and the next two print the independent results.

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    pkg="$rs/code/rust/cartan_nonlinear/Cargo.toml"
    cargo build --release --locked --offline --manifest-path "$pkg"
    cargo run --release --locked --offline --manifest-path "$pkg"
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script "$PWD/$rs/code/wolfram/cartan_nonlinear.wl"
