# Revision 3 — three constructions of the neutral contact saddle

## Uniform source and expectation

<!-- CLAIMS: C-001 -->
Use one dark Dirac adjoint at zero density and temperature with the Hermitian pseudoscalar bilinear $P=\sum_A\bar\psi_A i\gamma^5\psi_A$. Keep only the term $G_P P^2/2$ with positive coupling and a sharp spatial cutoff $\Lambda$. In cutoff units the coupling is $g=G_P\Lambda^2$, the bare mass is $m=m_d/\Lambda$, the source $j$ couples to $P$ in the Lagrangian, and $p=\langle P\rangle/\Lambda^3$. The free reference energy relative to zero source in units of $\Lambda^4$ is $W(j)=-(3/\pi^2)\int_0^1dr\,r^2(\sqrt{r^2+m^2+j^2}-\sqrt{r^2+m^2})$, with radial momentum $r=|\mathbf p|/\Lambda$. Thus $p(j)=-W'(j)$ and $dp/dj>0$ (DS-G56, DS-G62).

<!-- CLAIMS: C-002 -->
The Hubbard–Stratonovich source potential is $V_{\rm HS}(j)=W(j)+j^2/(2g)$. For a reduced Kohn–Sham construction use the same quadratic reference, with density kinetic functional $T(p)=W(j)+jp$ at $p=p(j)$. The Hartree interaction $-gp^2/2$ gives $V_{\rm KS}(p)=T(p)-gp^2/2$. Since $T'(p)=j$, both stationary equations reduce to $j=gp(j)$. On the reference family $V_{\rm HS}(j)-V_{\rm KS}(p(j))=(j-gp)^2/(2g)$, so the potentials coincide at stationarity. At $m=0.1$ and $g=1.25g_c$, with $g_c$ the contact critical coupling, the positive minimum has $p=0.053084943138$ and potential difference from the symmetric vacuum $-0.001221233001$ (DS-G62).

## Hartree Cornwall–Jackiw–Tomboulis construction

<!-- CLAIMS: C-003 -->
Let $G$ denote the dimensionless Hamiltonian-form Euclidean two-point propagator and $G_0$ its source-free counterpart. Let $B=-i\gamma^0\gamma^5$, with chirality matrix $\gamma^5$, and write $G_j^{-1}=i\nu-h_0-jB=G_0^{-1}-jB$ for Euclidean frequency $\nu$ and source-free reference Hamiltonian $h_0$. The $\operatorname{Tr}$ includes normalized frequency and momentum integrals and internal and Dirac traces. The expectation functional is $p[G]=-\operatorname{Tr}(BG)$, with the normalization $p[G_j]=p(j)$. At the retained direct Hartree order the two-particle-irreducible functional is
$$
\Gamma[G]=-\operatorname{Tr}\log G^{-1}
          -\operatorname{Tr}(G_0^{-1}G-1)-\frac{g}{2}p[G]^2 .
$$
The first term is normalized to the same vacuum subtraction as $W$. Varying $G$ yields $G^{-1}=G_0^{-1}-gp[G]B$. On $G_j$ the functional reduces to $W(j)+jp-gp^2/2$, giving the same saddle as the static density functional. This equality uses the common contact and Hartree truncation (DS-G62).

## Uniform temporal response

<!-- CLAIMS: C-004 -->
For time-dependent uniform sources let $\chi(w)=\delta p/\delta j$ denote the free reference susceptibility at dimensionless retarded frequency $w=\omega/\Lambda$. The HS kernel is $g^{-1}-\chi(w)$. Legendre transformation and the direct Hartree term give the density kernel $\chi(w)^{-1}-g$ for the projected Cornwall–Jackiw–Tomboulis and density functionals. With $\chi(w)=\chi_0+Z_{\rm HS}w^2+O(w^4)$, the density temporal coefficient is $Z_{\rm dens}=Z_{\rm HS}/\chi_0^2$. Writing each retarded kernel as $K(w)=K(0)-Z(w+i0)^2+O(w^4)$ defines positive temporal coefficients. At the positive broken saddle the static curvatures are $0.037316882356$ and $3.875277526252$, and their temporal coefficients are $0.028408997856$ and $4.305541801359$. The kernels have the same zero where $\chi(w)=1/g$ and $\chi$ is finite. The temporal expansion alone does not locate that zero (DS-G58, DS-G59, DS-G63).

<!-- CLAIMS: C-005 -->
Exchange and vertex corrections, spatial response, and an independent microscopic density functional are NOT COMPUTED in this comparison.
