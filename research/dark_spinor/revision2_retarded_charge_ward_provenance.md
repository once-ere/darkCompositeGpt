# Provenance of the conserving retarded paired-block calculation

<!-- CLAIMS: C-001 -->
The previously computed static screened gap uses $k_F=m_Z$, linearized speed $v_F=0.2$, and cutoff $\omega_c=0.02m_Z$. The residual charge vertex in the opposite-charge Nambu block is the identity. The current here is the finite-difference chord of its quasiparticle Hamiltonian divided by $Q=v_F|\mathbf q|$. The longitudinal subtraction sets the static spatial response to a pure gradient source to zero in the stated block. The approach checks the Ward identity for this particular vertex and gap. [Generalized Ward identities for paired fermions, Guo, Chien and He](https://arxiv.org/abs/1202.5234). (DS-B40, DS-B44, DS-B50.)

<!-- CLAIMS: C-002 -->
The computation is at a7962ba. Rust integrates the density and both current components using real transition matrix elements and the complex probe frequency. The absolute change in the Rust complex density at $\omega/d_F=2.4$ upon doubling the radial grid is $2.14\times10^{-9}$. Independent Python Gauss–Legendre integration of the archived gap reconstructs the density within $6.2\times10^{-7}$ in normalized units. The installed Wolfram kernel establishes the exact transition identity for general real eigenvector angles (DS-B50, DS-B51).

<!-- CLAIMS: C-003 -->
Reproduce from the repository root. Replace --retarded-charge by --retarded-charge-curve for the frequency CSV (DS-B51). The curve displays real and imaginary parts of the normalized response at the fixed $Q/d_F$ and broadening.

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    manifest="$rs/code/rust/mixed_pair_imbalance/Cargo.toml"
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin off_shell_gap -- --retarded-charge
    wl=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$wl" -noprompt -script "$PWD/$rs/code/wolfram/mixed_pair_retarded_ward.wl"
    python3 -B "$rs/code/python/mixed_pair_retarded_ward.py" \
      "$rs/figures/mixed_pair_off_shell_curve.csv"
