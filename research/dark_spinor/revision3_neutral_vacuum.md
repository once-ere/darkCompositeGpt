# Revision 3 — neutral pseudoscalar vacuum in a contact model

## Interaction and order parameter

<!-- CLAIMS: C-001 -->
Take a massive dark Dirac adjoint $\psi_A$ with three internal components, $A=1,2,3$, and zero temperature and dark fermion density. Define the Hermitian neutral bilinear $P=\sum_A\bar\psi_A i\gamma^5\psi_A$, where $\bar\psi_A$ is the Dirac adjoint and $\gamma^5$ is the chirality matrix. In this homogeneous contact benchmark add the parity-invariant interaction $G_P P^2/2$ to the Lagrangian, with $G_P>0$ and a three-momentum cutoff $\Lambda$. The Hubbard–Stratonovich auxiliary field $\phi$ replaces it with $\phi P-\phi^2/(2G_P)$. Use the stationary uniform fermion determinant and omit gauge exchange, exchange contractions of the contact, and auxiliary-field loops.

## Onset and stable saddle

<!-- CLAIMS: C-002 -->
Write $g=G_P\Lambda^2$, $m=m_d/\Lambda$ for the positive bare mass in cutoff units, $s=\phi/\Lambda$ and $r=|\mathbf p|/\Lambda$. The quadratic fermion Hamiltonian has particle and antiparticle energies $\sqrt{r^2+m^2+s^2}$ in units of $\Lambda$. Filling its negative-energy branch gives the potential relative to $s=0$, in units of $\Lambda^4$,
$$
V(s)=\frac{s^2}{2g}-\frac{3}{\pi^2}\int_0^1 dr\,r^2
       \left(\sqrt{r^2+m^2+s^2}-\sqrt{r^2+m^2}\right).
$$
The prefactor includes both spin states and three internal components. Its derivative is $s[1/g-F(s^2)]$, with $F(u)=(3/\pi^2)\int_0^1 dr\,r^2/\sqrt{r^2+m^2+u}$. The strictly decreasing positive $F$ tends to zero as $u$ grows. Thus $g_c=1/F(0)$ separates a symmetric minimum from two degenerate global minima at opposite nonzero $s$. At criticality the quadratic term vanishes and the quartic term is positive. This tests spontaneous breaking of ordinary parity within this uniform saddle (DS-G56).

<!-- CLAIMS: C-003 -->
At $m=0.1$ the critical coupling is $g_c=6.748410544367$. With $g=1.25g_c$ the minima are at $s=\pm0.447798737522$. The energy change is $-0.001221233001$ and the dimensionless curvature there is $0.037316882356$. The dressed fermion mass is $0.458828627405$ in cutoff units and the zero-total-momentum particle–antiparticle continuum begins at $0.917657254809$ in the same units (DS-G57).

<!-- CLAIMS: C-004 -->
The homogeneous condensate and two-particle threshold are distinct predictions of the specified contact model. An isolated collective pole, spatial gradients, matching the contact to zeugon exchange, and renormalized gravitational stress are NOT COMPUTED in this calculation.
