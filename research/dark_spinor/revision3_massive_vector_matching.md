# Revision 3 — matching the massive zeugon to a neutral contact

## Local vector exchange and projection

<!-- CLAIMS: C-001 -->
Use signature $(+---)$ and the compact adjoint dark Dirac field $\psi_A$, $A=1,2,3$. The two massive real components of the zeugon have mass $m_Z$ and couple with strength $g_d$ to currents $J^a_\mu=\bar\psi\,\gamma_\mu T_d^a\psi$, $a=1,2$, where $T_d^a$ are the Hermitian adjoint generators with $\operatorname{tr}(T_d^aT_d^b)=2\delta^{ab}$ and $\gamma_\mu$ are the Dirac matrices. At zero exchanged momentum, the massive field has algebraic terms $m_Z^2 A^a_\mu A^{a\mu}/2+g_d A^a_\mu J^{a\mu}$. Completing the square yields $-g_d^2\sum_{a=1,2}J^a_\mu J^{a\mu}/(2m_Z^2)$. This is the leading local massive-vector term.

<!-- CLAIMS: C-002 -->
Project the exchanged fermion bilinears onto the neutral Hermitian pseudoscalar $P=\sum_A\bar\psi_A i\gamma^5\psi_A$. With $\Gamma_P=i\gamma^5$, the spinor matrix coefficient for the crossed tensor $\Gamma_{P,\alpha\delta}\Gamma_{P,\gamma\beta}$ is $\operatorname{tr}(\gamma_\mu\Gamma_P\gamma^\mu\Gamma_P)/16=1$. The exchange of Grassmann factors gives a separate minus sign. Projecting both crossed compact bilinears to the singlet inserts $\delta_{AD}/3$ and $\delta_{CB}/3$, where $A,B,C,D$ on $\delta$ label compact indices. The internal contraction is therefore $\sum_{a=1,2}\operatorname{tr}(T_d^a T_d^a)/9=4/9$. In the truncation keeping this one channel, its $+G_P P^2/2$ coupling is $G_P=4g_d^2/(9m_Z^2)$ (DS-G60).

## Comparison with the vacuum threshold

<!-- CLAIMS: C-003 -->
Use coupling $g=G_P\Lambda^2$ for a spatial cutoff $\Lambda$ and $\alpha_d=g_d^2/(4\pi)$. The zero-momentum matched term gives $g=(16\pi\alpha_d/9)(\Lambda/m_Z)^2$. For the homogeneous determinant with three internal components, the reciprocal critical coupling is
$$
\frac1{g_c}=\frac{3}{\pi^2}\int_0^1\frac{r^2\,dr}{\sqrt{r^2+(m_d/\Lambda)^2}}\le\frac3{2\pi^2},
$$
where $r$ is the loop momentum magnitude in cutoff units and $m_d$ is the bare dark-fermion mass. At $\alpha_d=0.1$ and $\Lambda\le m_Z$ the local term gives $g\le0.55851$, below the lower threshold bound $g_c\ge2\pi^2/3\simeq6.57974$. At the comparison point $\Lambda=m_Z$ and $m_d/\Lambda=0.1$, $g/g_c=0.08276$. The cutoff edge is an upper estimate on the retained local term. The derivative expansion itself requires exchanged momenta much smaller than $m_Z$ (DS-G56, DS-G61).

<!-- CLAIMS: C-004 -->
Finite-momentum vector exchange, the residual massless vector kernel, the other Fierz channels, and an additional microscopic attraction are NOT COMPUTED in this one-channel comparison.
