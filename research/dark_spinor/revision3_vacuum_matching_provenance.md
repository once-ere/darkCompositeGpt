# Provenance of the vacuum renormalization condition

<!-- CLAIMS: C-001 -->
The cutoff, Dirac multiplicity, mass and subtracted proper-time potential are the prior contact benchmark. The new finite condition matches the homogeneous vacuum stress to the prescribed present Friedmann geometry and uses the separately measured Einstein coefficient in the same vacuum. Rust evaluates the contact difference, radiation-independent vacuum target and scale-partition derivative. At GitHub main commit 8189061 the installed Wolfram kernel solves the saddle and performs the cancellation with 90-digit working precision. It also checks the proper-time derivative and the curvature matching coefficient using the exponential integral representation (DS-G81, DS-G82, DS-G99d, DS-G99e, DS-G99f).

<!-- CLAIMS: C-002 -->
The separation plot uses the normalizations $q=\mu/\Lambda$, $V_L/\Lambda^4$, and $R/\Lambda^4$. The figure is insensitive to the tiny net constant at its plot scale. The high-precision report records the symmetric reference separately. Neither the plot nor the report treats the geometric input as a prediction of the condensate model (DS-G99d, DS-G99e).

<!-- CLAIMS: C-003 -->
Run from the repository root. Append -- --curve to the Cargo command for the figure input (DS-G99e).

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    manifest="$rs/code/rust/neutral_vacuum/Cargo.toml"
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin neutral_vacuum_matching
    wl=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$wl" -noprompt -script "$PWD/$rs/code/wolfram/neutral_vacuum_matching.wl"
