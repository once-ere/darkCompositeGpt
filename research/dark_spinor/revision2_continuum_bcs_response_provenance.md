# Provenance of the cutoff-removed contact response

<!-- CLAIMS: C-001 -->
DS-B65 fixes the physical inverse scattering length to zero and removes the relative momentum cutoff $\Lambda$ after subtracting the vacuum two-body loop. The mass and chemical potential are fixed to $m_f=1$ and $\mu=1/2$. The parameter $\Delta$ is a real uniform gap determined by bisection in Rust. Rust integrates the radial difference $1/(2E_k)-1/(2\varepsilon_k)$, with $\varepsilon_k=k^2/(2m_f)$ and $E_k=[(\varepsilon_k-\mu)^2+\Delta^2]^{1/2}$, using rationalized arithmetic. The reported sequence uses three finite windows and an infinite-domain compactification. Wolfram independently integrates over $0\le k<\infty$ and solves for $\Delta$ at arbitrary precision (DS-B65). [Engelbrecht, Randeria and Sá de Melo, Phys. Rev. B 55, p. 15154, Eq. (3)](https://doi.org/10.1103/PhysRevB.55.15153).

<!-- CLAIMS: C-002 -->
DS-B66 computes the coupled amplitude, phase and density response after the frequency integral. Rust forms the Pauli traces by contracting unit Bogoliubov vectors, integrates the gap-subtracted pair block at the same $\Delta$, and solves its two-by-two vertex system before applying Coulomb screening. The positive parameter $e_d^2=0.15$ enters only in the Coulomb kernel. Wolfram independently multiplies explicit Pauli matrices, integrates the regularized pair block and the five remaining mixed or density entries with arbitrary precision using complex spectral denominators, and checks the exact uniform number constraints analytically. The figure uses the Rust CSV rows at $|q|=0.8$ and imaginary-frequency magnitude $\Omega=0.6$, plus the Wolfram solution when the numeric cutoff is infinite (DS-B66).

<!-- CLAIMS: C-003 -->
Run from the repository root. Both programs display their check results in the terminal.

<!-- CLAIMS: C-004 -->
    rs=research/dark_spinor
    cargo run --release --locked --offline \
      --manifest-path "$rs/code/rust/continuum_bcs_response/Cargo.toml"
    kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$kernel" -noprompt -script "$PWD/$rs/code/wolfram/continuum_bcs_response.wl"
