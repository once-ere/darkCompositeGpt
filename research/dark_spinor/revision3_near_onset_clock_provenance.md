# Provenance of the radiation-era formation clock

<!-- CLAIMS: C-001 -->
The expansion about the neutral contact-model critical point uses the derivatives computed at dbb1a7c. The radiation background follows from $H^2=8\pi\rho/(3M_{\rm Pl}^2)$ and $\rho=(\pi^2/30)g_\rho T_\gamma^4$ with the unreduced Planck mass $M_{\rm Pl}$. The order-parameter calculation uses the leading overdamped equation $ds_*/du=s_*(u-s_*^2)$. Substituting $s_*^{-2}$ gives a linear first-order equation with a quadrature solution. The implementation keeps the integrand scaled by $e^{-u^2}$. Wolfram evaluates the same quadrature as $\sqrt\pi\, e^{-u^2}\operatorname{erfi}(u)/2$ and independently evolves the original scaled equation using IDA for the reference friction. The code and output are archived at a3f4ee4 (DS-G92, DS-G95, DS-G96).

<!-- CLAIMS: C-002 -->
Run from the repository root. The --curve option on the Rust binary gives the source and instantaneous stationary value in the scaled variables for the reference-friction figure (DS-G96).

<!-- CLAIMS: C-003 -->
    rs=research/dark_spinor
    manifest="$rs/code/rust/neutral_formation/Cargo.toml"
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin formation_clock
    wl=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$wl" -noprompt -script "$PWD/$rs/code/wolfram/neutral_formation_clock.wl"
