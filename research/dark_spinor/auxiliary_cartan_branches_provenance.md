# Provenance of the disconnected auxiliary Cartan calculation

<!-- CLAIMS: C-001 -->
At fixed isotropic curvature the Cartan action reduces to a polynomial in the real $4\times4$ auxiliary matrix $f$. With $A_f=\beta+2\kappa\chi$, the quadratic form is the coframe wedge identity and the quartic term is $24\det f$. Rust computes the exact diagonal gradients and opposite-sign Hessian exchange blocks at $A_f=6$. Wolfram differentiates the underlying polynomial with respect to all sixteen matrix entries, verifies the split stationary points and diagonalizes the full Hessian. The two independent implementations and scan data are on main at 205f89e (DS-G90, DS-G91, DS-G94).

<!-- CLAIMS: C-002 -->
Run from the repository root. Append -- --curve to the Cargo command for the figure data, the normalized action-density difference along the aligned and split matrix paths at $A_f=6$ (DS-G94).

<!-- CLAIMS: C-003 -->
    rs=research/dark_spinor
    manifest="$rs/code/rust/noncompact_gauge/Cargo.toml"
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin auxiliary_branches
    wl=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$wl" -noprompt \
      -script "$PWD/$rs/code/wolfram/auxiliary_cartan_branches.wl"
