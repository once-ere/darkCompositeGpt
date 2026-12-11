# Provenance of the cutoff-removed transverse response

<!-- CLAIMS: C-001 -->
The zero-temperature continuum benchmark has $m_f=1$, $\mu=1/2$, $a_s^{-1}=0$ and a real gap $\Delta$ fitted by vacuum-loop subtraction at fixed scattering length $a_s$. DS-B69 covers the contact saddle, total number density, current loop and screened transverse propagator. The Rust extension keeps the prior scalar executable as its default. It computes the axial angle integral with composite Simpson quadrature and uses a rationalized number integrand. The Rust results compare finite cutoffs 16, 64 and 256 with mapped infinite-domain quadrature. Installed Wolfram independently evaluates explicit two-by-two Pauli traces, azimuthal and uniform interband identities, direct unbounded integrals and the paired gap (DS-B65, DS-B69).

<!-- CLAIMS: C-002 -->
DS-B70 covers a two-field Gaussian system in which the fermion kernel $K_T$ sees the sum $A_T+b_T$ of Maxwell and auxiliary transverse amplitudes, with auxiliary compliance $f_T=6$. The Maxwell inverse kernel is $(q^2+\Omega^2/c_T^2)/(4\pi e_d^2)$ with $c_T=4$ and $e_d^2=0.15$. Rust uses the closed stationary solution. Wolfram solves the two-by-two sourced system independently. The comparison figure uses the static rows from the highest-resolution infinite-domain Rust table (DS-B70).

<!-- CLAIMS: C-003 -->
Run from the repository root. Both commands write results to the terminal.

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    pkg="$rs/code/rust/continuum_bcs_response/Cargo.toml"
    cargo run --release --locked --offline --manifest-path "$pkg" --bin transverse
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script "$PWD/$rs/code/wolfram/continuum_transverse.wl"

<!-- CLAIMS: C-005 -->
To extract the plotted rows from the retained result, run this terminal command from the repository root (DS-B69, DS-B70).

<!-- CLAIMS: C-006 -->
    awk -F, 'NR==1 || ($1=="infinite" && $2==2048 && $5==0)' \
      research/dark_spinor/results/continuum_transverse_rust.csv
