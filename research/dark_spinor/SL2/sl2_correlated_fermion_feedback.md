# Fermion determinant feedback in the correlated SL2 measure

## The jointly normalized law

<!-- CLAIMS: C-001 -->
On the unit four-torus use the spacelike gauge representative $E=\left(\begin{smallmatrix}e^l&u^\mathsf T T\\0&T\end{smallmatrix}\right)$, with $u=z/\sqrt{1+|z|^2}$ and real upper triangular $T$ with positive diagonal. Its ten real coordinates and the real components of the four traceless complex connection matrices $A_\mu$ have independent Gaussian Fourier amplitudes with variances $(1+4\pi^2|k|^2)^{-8}$ for $k\in\mathbb Z^4$. Call the corresponding expectation $\mathbb E_0$. Write $W_{\rm geom}=\exp[-\lambda V-\kappa\mathcal I+i\alpha\mathcal R-i\xi V]$ for nonnegative $\lambda,\kappa$ and real $\alpha,\xi$. Here $V=\int\det E\,d^4x$, $\mathcal I$ is the integral of the squared coframe curvature norm, and $\mathcal R$ the Einstein–Cartan curvature integral. All curvature contractions use the inverse coframe and volume density $\det E$. Both positive modulus coefficients may be zero (DS-G99a, DS-G99b, DS-G99c, DS-G99f).

<!-- CLAIMS: C-002 -->
Choose Hermitian Euclidean Dirac matrices $\gamma^a$ with anticommutator $2\delta^{ab}I$. Let $B_\mu=\sum_a\gamma^a(E^{-1})^\mu{}_a$, $\Omega_\mu=\operatorname{diag}(A_\mu,-A_\mu^\dagger)$, and
$$
K_J=-i\sum_\mu\left[B_\mu\partial_\mu+\frac12\partial_\mu B_\mu+
\frac12(B_\mu\Omega_\mu-\Omega_\mu^\dagger B_\mu)\right]+\sum_\mu B_\mu J_\mu
$$
for a real bounded periodic source $J$. The skew-adjoint Dirac operator is $i K_J$, and the massive resolvent is $S_J=(m+iK_J)^{-1}$ at prescribed $m>0$. At fixed Pauli–Villars scale $M>0$ define the one-flavor subtracted log determinant by
$$
\Phi[J]=-\int_{[0,M^2]^3}\operatorname{Tr}(m^2+t_1+t_2+t_3+K_J^2)^{-3}\,d^3 t .
$$
Equivalently it is the combined trace of half the four logarithms at squared masses $m^2+jM^2$ and coefficients $(1,-3,3,-1)$ for $j=0,\ldots,3$. This is a finite nonpositive real function of a real source and fixed geometry (DS-G99d, DS-G99e, DS-G99f).

<!-- CLAIMS: C-003 -->
For flavor count $n_f\ge1$ define
$$
Z[J]=\mathbb E_0[W_{\rm geom}\exp(n_f\Phi[J])],
\qquad
\langle X\rangle_J=\frac{\mathbb E_0[X W_{\rm geom}\exp(n_f\Phi[J])]}{Z[J]}.
$$
At zero phase the numerator for $X=1$ is strictly positive. Continuity in $\alpha,\xi$ gives a nonzero normalizer near zero phase at each fixed real source, hence locally in the source near any such point. At any real source and phase with nonzero normalizer the geometry and trace cutoffs can be removed from this law. The spinor trace cutoff is applied to the resolved trace-class operator. The determinant trace and the other actions converge samplewise and $|W_{\rm geom}\exp(n_f\Phi[J])|\le1$. The normalized densities converge in $L^1$ on the common reference space, with uniformly bounded norms. The fixed Wilson traces are tight in absolute variation, again using convergence of the correlated transports and domination by the normalized weight. This construction includes the determinant contribution in the geometry weight (DS-G99e, DS-G99f).

## Response of the normalized interacting law

<!-- CLAIMS: C-004 -->
For source direction $u$ write $s_u=D_u\Phi$ and $s_{uv}=D_uD_v\Phi$. These derivatives exist in the source supremum norm. The estimates follow by factoring $(s+K_J^2)^{-3}$ into six resolvents at spectral parameters $\pm i\sqrt s$ for $s\ge m^2$. Each belongs to Schatten class $S_6$, whose norm is the sixth root of the sum of sixth powers of singular values. A derivative inserts a bounded multiplication matrix between two resolvents. The coefficients have all the Gaussian moments needed to dominate the trace and its first two derivatives at any bounded set of real sources. Together with the bound on $\exp(n_f\Phi[J])$ this justifies differentiating the ensemble average and passing to the cutoff limit in the formulas (DS-G99e, DS-G99f).

<!-- CLAIMS: C-005 -->
For a scalar random observable $Y$ and a scalar or matrix random observable $X$, define $\operatorname{Cov}_J(X,Y)=\langle XY\rangle_J-\langle X\rangle_J\langle Y\rangle_J$, with bilinear extension for complex arguments. Differentiating the generating function gives the exact polarization form of the coupled law:
$$
-D_uD_v\log Z[J]=-n_f\langle s_{uv}\rangle_J
-n_f^2\,\operatorname{Cov}_J(s_u,s_v).
$$
The covariance term is the response of the geometry distribution to the source. The log is used locally wherever the normalizer is nonzero. At zero or a constant periodic source, the translation-invariant geometry average makes this bilinear form diagonal in the Fourier transfer $Q\in2\pi\mathbb Z^4$. Each matrix coefficient is bounded uniformly in $Q$, since the estimates use the supremum norms of the source directions. A prescribed positive bare inverse $(|Q|^2+\mu_b^2)I$ augmented by $g_b$ times this polarization has a unique screened inverse at all transfers if $g_b\sup_Q\|\Pi(Q)\|<\mu_b^2$ for $\mu_b>0$ and $g_b\ge0$. For $Q\ne0$ take the inverse on the transverse subspace (DS-G99f).

<!-- CLAIMS: C-006 -->
Let $B(u)=\sum_\mu B_\mu u_\mu$. The exact unamputated vertex is the negative source derivative of the average resolvent:
$$
-D_u\langle S_J\rangle_J=\langle S_J\,iB(u)\,S_J\rangle_J
-n_f\operatorname{Cov}_J(S_J,s_u).
$$
Fourier matrix elements give the off-shell vertex for each incoming momentum and periodic transfer. At zero or a constant source, in a positive law the averaged diagonal propagator blocks are invertible because $\operatorname{Re}\langle f,S_Jf\rangle=m\|S_J f\|^2$ conditionally, so amputation uses their inverses. For complex phases the unamputated vertex still exists wherever $Z[J]\ne0$, and amputation applies at invertible blocks. Gauge covariance $K_{J+d\chi}=e^{-i\chi}K_J e^{i\chi}$ for smooth periodic $\chi$ gives $s_{d\chi}=0$. The invariance of the full normalizer gives the Ward contraction in both polarization indices. Hence the determinant covariance term has zero contraction with a gradient source. The propagator term has the exact Ward contraction between the inverse propagator blocks after amputation. The transverse vertex uses the projection perpendicular to $Q$ of the full expression, including the covariance (DS-G99d, DS-G99e, DS-G99f).

## A two-lapse replay

<!-- CLAIMS: C-007 -->
For a positive equal prior on lapses one and two, take $T=I$, zero shift and $A_\mu=0$, one flavor, $m=0.7$, $M=2.5$, and a constant source $J=(0.8,0,0,0)$. In each sample the determinant is twice the sum over Fourier momenta and four masses of the weighted logarithm of $m_j^2+|\mathbf p|^2+(p_0+0.8)^2/s^2$, where $s$ is the lapse. At Fourier cube radius $14$ the posterior weight of lapse one is approximately $0.790469779215$. The polarization entry for changing the constant temporal source is $0.663800008427$, with covariance contribution $-0.208552326707$. For an external probe with real twist $(0.6,0.2,-0.3,0.4)$ and with the determinant loop periodic the derivative of the scalar propagator trace divided by four is $-0.324980855516$, including the covariance contribution $-0.054958463373$. These are finite-cube benchmarks for a two-point geometry prior. The continuum theorem treats the full correlated field prior and keeps the probe mass and the Pauli–Villars scale fixed. A dynamical neutral pairing gap and a removal of this subtraction scale are separate unresolved equations (DS-G99f).
