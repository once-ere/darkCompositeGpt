# Revision 3 finite-transfer static vacuum exchange

<!-- CLAIMS: C-001 -->
Use the static nonrelativistic neutral two-channel Hamiltonian from the massive and Coulomb vacuum bounds. Assume equal constituent masses $m_d=5m_Z$, reduced mass $\mu=m_d/2$, and $\alpha_d=0.1$. Let $P$ denote the normalized charged-channel combination and $N$ the neutral basis vector. The radial matrix potential has diagonal entries $-\alpha_d/r$ and $0$, and off-diagonal entry $-\sqrt{2}\alpha_d e^{-m_Z r}/r$. The energies are measured relative to the static two-particle threshold (DS-G12, DS-B26, DS-B27).

<!-- CLAIMS: C-002 -->
For radial momentum magnitudes $p$ and $k$ and mediator mass $M$, the angular average of the propagator for $pk>0$ is
$$
I_M(p,k)=\frac12\int_{-1}^1\frac{dy}{p^2+k^2-2pky+M^2}
=\frac{1}{4pk}\log\frac{(p+k)^2+M^2}{(p-k)^2+M^2}.
$$
The massive term uses $M=m_Z$ and the Coulomb term uses $M=0$ as a separate contribution. At $p=0$, the finite limit is $I_M(0,k)=1/(k^2+M^2)$, with the symmetric limit at $k=0$. The Coulomb logarithm is singular on $p=k>0$. At $p=0.3m_Z$ and $k=0.5m_Z$, the values of $m_Z^2 I_M$ are 0.759125881138 for massive exchange and 4.620981203733 for Coulomb exchange (DS-B36).

<!-- CLAIMS: C-003 -->
For reduced radial wavefunctions vanishing at the origin, the off-diagonal quadratic form satisfies $|\langle u_P,V_{PN}u_N\rangle|\leq c\sqrt{T_PT_N}$, where $T_i=\|u_i'\|^2/(2\mu)$ and $c=2\mu\sqrt{2}\alpha_d/m_Z$. The bound follows from $|u_i(r)|\leq\sqrt r\,\|u_i'\|$ and integration of the Yukawa factor. Completing the square leaves at least $(1-c^2)T_P$ and the Coulomb term when $c<1$. The exact radial Coulomb ground energy with this kinetic coefficient gives $E/m_Z\geq-0.025$ for the benchmark (DS-B26, DS-B27, DS-B37).

<!-- CLAIMS: C-004 -->
For an upper bound, use the span of normalized radial orbitals $u_{\beta}(r)=2\beta^{3/2}r e^{-\beta r}$ in their respective channels. Diagonal entries are $\beta_P^2/(2\mu)-\alpha_d\beta_P$ and $\beta_N^2/(2\mu)$. The off-diagonal is $-4\sqrt{2}\alpha_d(\beta_P\beta_N)^{3/2}/(\beta_P+\beta_N+m_Z)^2$. With $\beta_P/m_Z\simeq0.2805854$ and $\beta_N/m_Z\simeq0.6192623$, the lower eigenvalue gives the rounded-outward interval $-0.025\leq E_{S,\inf}/m_Z\leq-0.0137377$. Here $E_{S,\inf}$ is the bottom of the static radial S-wave spectrum. The upper bound lies below the pure Coulomb value $-0.0125$. The admixture in the trial vector is a variational quantity. Relativistic bound-state masses, dynamical gauge effects, and a nonzero vacuum order parameter remain NOT COMPUTED by this calculation (DS-B27, DS-B37).
