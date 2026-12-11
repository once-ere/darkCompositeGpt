# Provenance of the common-number phase response

<!-- CLAIMS: C-001 -->
The model uses a constant positive pair gap and a symmetric central shell with half-width about $41.415$ gap units. The selected source couples to common fermion number, whose Nambu matrix is $\tau_3$. The longitudinal Ward contacts $C_j$ and $\int uw$ are fixed in the regulated shell by the transition relation $Eu-Qj=w$. The phase is eliminated by taking the Schur complement of its scalar inverse $P$. The finite-frequency result implements number conservation in this reduced benchmark. [Guo, Chien and He, generalized Ward identities](https://arxiv.org/abs/1202.5234). (DS-B52.)

<!-- CLAIMS: C-002 -->
Rust computes the tensor, checks both contracted responses, and bisects the acoustic phase pole. Wolfram proves the Ward and homogeneous density cancellations algebraically and independently integrates the phase kernel and finds its pole. Varying the Rust radial grid changes the pole at $Q=0.3$ by $4.3\times10^{-12}$ with the angular grid held fixed. Independent continuum angular quadrature shifts the pole by about $5.9\times10^{-6}$. The checks and data are at 5bad329 (DS-B52, DS-B53).

<!-- CLAIMS: C-003 -->
Run from the repository root. Replace --common-phase by --common-phase-curve for the figure CSV with the acoustic pole frequency and phase speed (DS-B53).

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    manifest="$rs/code/rust/mixed_pair_imbalance/Cargo.toml"
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin off_shell_gap -- --common-phase
    wl=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$wl" -noprompt -script "$PWD/$rs/code/wolfram/mixed_pair_common_phase.wl"
