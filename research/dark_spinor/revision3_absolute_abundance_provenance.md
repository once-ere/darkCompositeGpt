# Provenance of the proper-time pole and abundance calculation

<!-- CLAIMS: C-001 -->
The parity-even fermion determinant is $\tfrac12\operatorname{Tr}\log(\mathcal D^\dagger\mathcal D)$ before the fermion effective-action sign is applied, where $\mathcal D=\gamma_\mu\partial_\mu+m_d+i\gamma_5s$. Expanding the proper-time heat trace about constant $s_0$ inserts $2s_0\delta s-i\gamma_\mu\gamma_5\partial_\mu\delta s$ twice. The spin trace for the two momentum insertions is $4(4s_0^2+p_E^2)$. The Gaussian loop integral and ordered insertion integral give the stated $E_1$ kernel. The single $\delta s^2$ insertion cancels the tree quadratic constant by the gap equation. Rust and Wolfram evaluate the pole residue with the same proper-time cutoff, using direct quadrature and the exponential-integral representation respectively (DS-G81, DS-G99a).

<!-- CLAIMS: C-002 -->
The two-photon input is the finite fermion triangle with no additional local two-photon matching terms in this benchmark. Wolfram independently uses $4\int dx\,dy\,(1-4xy)/(1-4\tau xy)$ and $4\int dx\,dy/(1-4\tau xy)$ on $x,y\ge0$, $x+y\le1$, to reproduce the scalar and pseudoscalar form factors. The parity-even determinant sets the pole normalization. The matched charged-fermion loops determine the decay observable. Rust and Wolfram check zero scalar–dual interference in a linear polarization basis at 28ece35 (DS-G99a, DS-G99b). [Standard fermion-loop expressions](https://www.ippp.dur.ac.uk/~mspannow/files/Review2_Djouadi.pdf#page=92).

<!-- CLAIMS: C-003 -->
The late equation is $\dot Y_B=-\lambda(Y_B-Y_B^{\rm eq})$ with $\lambda=\Gamma K_1(x)/K_2(x)$, $x=M_B/T_d$, and $K_n$ modified Bessel functions. For $x>2$, $K_2=K_0+2K_1/x$ and $K_0<K_1$ give $\lambda>\Gamma/2$. Thus the terminal yield is bounded by its initial value times $e^{-\Gamma\Delta t/2}$ plus the maximum late equilibrium yield. The inequality $E\ge(p+M_B)/\sqrt2$ and the Bose factor bound $n(E)\le 2e^{-E/T_d}$ give the late maximum used by Rust. The present conversion uses current visible entropy density $2891.2\,{\rm cm}^{-3}$ and critical density divided by $h^2$ equal to $1.053672\times10^{-5}\,{\rm GeV\,cm}^{-3}$. Wolfram checks the reference Bose density by a Bessel sum and independently evaluates the late bound and reference Friedmann vacuum density. The original pole and abundance code is at ec549ef, with the added checks at 28ece35 (DS-G99a, DS-G99c).

<!-- CLAIMS: C-004 -->
Run from the repository root. Append -- --curve to the Cargo command for the fixed-mass equilibrium yield used in the figure (DS-G99c).

<!-- CLAIMS: C-005 -->
    rs=research/dark_spinor
    manifest="$rs/code/rust/neutral_vacuum/Cargo.toml"
    cargo run --offline --locked --release --manifest-path "$manifest" \
      --bin neutral_absolute_abundance
    wl=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
    "$wl" -noprompt \
      -script "$PWD/$rs/code/wolfram/neutral_absolute_abundance.wl"
