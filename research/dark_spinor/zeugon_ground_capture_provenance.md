# Provenance of the zeugon ground-state capture calculation

<!-- CLAIMS: P-001 -->
The capture overlap is from the leading Coulomb result with reduced mass $M/2$. The project spin-resolved two-photon amplitudes and the Coulomb wavefunction at the origin give the widths. For bound multiplet degeneracy $d_J=2J+1$, Maxwell detailed balance gives the ratio
$$n_+^{\rm eq}n_-^{\rm eq}/n_J^{\rm eq}=(9/d_J)(M^2T_d/(2\pi M_B))^{3/2}e^{-E_B/T_d}.$$
 Here $M_B=2M-E_B$. Multiplication by the capture spin fraction $d_J/9$ gives the same ionization rate for both retained multiplets (DS-G32, DS-G33, DS-G88). [Leading Coulomb capture, Eq. 2.5](https://arxiv.org/pdf/1407.7874#page=4).

<!-- CLAIMS: P-002 -->
Rust CVODE evolves the coupled system at 8e51bc3 and uses a 384-interval capture quadrature. Doubling the initial 192-interval grid shifts the mass by $0.015\,{\rm GeV}$. Wolfram independently integrates the thermal rate to infinite relative momentum at the reported bath-locked test point. The earlier population and annihilation-heating output modes were compared byte-for-byte against their archived reports (DS-G78, DS-G85, DS-G87, DS-G88).

<!-- CLAIMS: P-003 -->
Reproduce from the repository root. Replace the final argument `--capture` with `--capture-curve` to regenerate the CSV. The companion figure compares the recorded yields against $x=M/T_d$ at their respective fitted masses.

<!-- CLAIMS: P-004 -->
    rs=research/dark_spinor
    manifest="$rs/code/rust/zeugon_boltzmann/Cargo.toml"
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin kinetic_populations -- --capture
    wl=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$wl" -noprompt -script "$PWD/$rs/code/wolfram/zeugon_ground_capture.wl"
