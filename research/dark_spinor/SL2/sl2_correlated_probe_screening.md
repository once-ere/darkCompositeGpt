# Cutoff-free Pauli–Villars probe screening on correlated SL2 geometry

## A trace-class determinant difference

<!-- CLAIMS: C-001 -->
On the unit four-torus use the correlated reference for a spacelike coframe $E$ and traceless complex connection matrices $A_\mu$ in their chosen spin frame. The coframe chart is $E=\left(\begin{smallmatrix}e^l&u^\mathsf T T\\0&T\end{smallmatrix}\right)$ with $u=z/\sqrt{1+|z|^2}$ and $T$ upper triangular with positive diagonal. The independent real Gaussian chart and connection coordinates have Fourier variances $(1+4\pi^2|k|^2)^{-8}$. Let $\mathbb E$ denote a normalized positive or complex correlated geometry law whose density is bounded relative to this reference and whose action is invariant under translating the coordinates. Take Hermitian Euclidean Dirac matrices $\gamma^a$ with $\{\gamma^a,\gamma^b\}=2\delta^{ab}I$. Put $B_\mu=\sum_a\gamma^a(E^{-1})^\mu{}_a$ and $\Omega_\mu=\operatorname{diag}(A_\mu,-A_\mu^\dagger)$. For a real bounded periodic vector source $J_\mu$ define the self-adjoint operator on the first Sobolev space (DS-G99d, DS-G99e)
$$
K_J=-i\sum_\mu\left[B_\mu\partial_\mu+\frac12\partial_\mu B_\mu+
\frac12(B_\mu\Omega_\mu-\Omega_\mu^\dagger B_\mu)\right]+\sum_\mu B_\mu J_\mu .
$$

<!-- CLAIMS: C-002 -->
Use a probe mass $m>0$, a fixed Pauli–Villars subtraction scale $M>0$, and squared masses $m_j^2=m^2+jM^2$ with coefficients $c_j=(-1)^j\binom3j$ for $0\le j\le3$. Use the following finite difference of determinants as a spectral trace:
$$
\Phi[J]=\operatorname{Tr}\!\left[\frac12\sum_{j=0}^3c_j\log(m_j^2+K_J^2)\right]
=-\int_{[0,M^2]^3}\operatorname{Tr}\big[(m^2+t_1+t_2+t_3+K_J^2)^{-3}\big]\,d^3t.
$$
The scalar identity follows by writing the third forward difference as a triple integral of the third derivative of the logarithm. The trace is taken only after combining the logarithms. The integral expression is nonpositive (DS-G99e).

<!-- CLAIMS: C-003 -->
To see cutoff removal, let $s=m^2+t_1+t_2+t_3>0$. The integrand operator factors into six resolvents, three at $i\sqrt s$ and three at $-i\sqrt s$. Each maps $L^2$ to the first Sobolev space $H^1$, and belongs to the Schatten class $S_6$, meaning its singular values have a finite sum of sixth powers. This follows by factoring through the embedding $H^1\hookrightarrow L^2$, whose squared mode weights are $(1+4\pi^2|k|^2)^{-1}$. In four dimensions their cubes are summable. The product is trace class by Hölder's inequality for singular-value norms. A bounded source derivative inserts another resolvent and a multiplication operator $\sum_\mu B_\mu\,\delta J_\mu$. The first two source derivatives of the trace therefore exist and use the same trace-class product bounds, with the added resolvents bounded by $1/m$ in operator norm (DS-G99e).

<!-- CLAIMS: C-004 -->
For averaging these estimates, the graph bound can be taken polynomial in the supremum norms of $E$, its inverse, their first derivatives, and the connection and source. Indeed, setting $D_0=\sum_\mu B_\mu\partial_\mu$, the symmetric part of $B_\mu B_\nu$ in $\|D_0 f\|^2$ gives the coframe metric quadratic form on derivatives, with lower bound $\|E\|_\infty^{-2}\|\nabla f\|^2$. Integrating by parts in its antisymmetric part cancels the two derivatives of $f$ and bounds the remaining term by a constant times $\|\partial[B_\mu,B_\nu]\|_\infty\|f\|\|\nabla f\|$. The lower-order operator is bounded by the indicated norms. Cauchy–Schwarz then controls $\|\nabla f\|$ by a polynomial graph bound. The coefficient norms in that bound have moments of every fixed order. The coframe formulas express them through products of Gaussian suprema and exponentials of such suprema. The weighted sums of absolute Gaussian coefficients have finite exponential moments by Jensen's inequality with the summable weights of this reference (DS-G99e).

<!-- CLAIMS: C-005 -->
Along removal of the geometry Fourier truncations the operators converge from $H^1$ to $L^2$ samplewise. The resolvent identity then gives $S_6$ convergence of each of the six resolvents by placing one difference next to the $H^1$ regularity of the other resolvent. Their products and source derivatives converge in trace norm, using common moment bounds for the Fourier-truncated coefficients. For a spinor trace cutoff one may take the trace of the resulting trace-class operator against the projection on finitely many Fourier modes and then let that projection tend strongly to identity. The trace-norm convergence also permits that trace cutoff to be removed jointly with the geometry cutoff. This prescription takes the trace of the resolved continuum operator. It makes no uniform trace assertion for compression of the Dirac operator before taking its resolvents. Averaging and replacing geometry integrals by their convergent grid weights are justified by the moment bounds and bounded normalized densities (DS-G99d, DS-G99e).

## Polarization and screened inverse

<!-- CLAIMS: C-006 -->
Use the Hessian of $-\mathbb E\Phi[J]$ at $J=0$ as the polarization. Its matrix $\Pi_{\mu\nu}(Q)$ is evaluated on the source waves $e^{-iQ\cdot x}$ in direction $\mu$ and $e^{iQ\cdot x}$ in direction $\nu$, by complex bilinear extension of the real Hessian. Here $Q\in2\pi\mathbb Z^4$ is any probe transfer within the periodic volume. Translation invariance makes the Hessian diagonal in transfer. Under a real periodic gauge change $J\mapsto J+d\chi$, multiplication by $e^{-i\chi}$ intertwines the operators $K_J$ and $K_{J+d\chi}$. Unitary invariance of the entire spectral trace gives $\Phi[J+d\chi]=\Phi[J]$ and yields $\sum_\mu Q_\mu\Pi_{\mu\nu}(Q)=0$ and the contraction in the other index. This Ward identity holds for the cutoff-free trace. Each matrix entry is uniformly bounded in $Q$ by the resolvent derivative estimate, since the source waves are bounded by one (DS-G99e).

<!-- CLAIMS: C-007 -->
For prescribed $\mu_b>0$ and $g_b\ge0$ define the screened response at $Q\ne0$ as the inverse of $(|Q|^2+\mu_b^2)I+g_b\Pi(Q)$ restricted to the orthogonal complement of $Q$. At $Q=0$ use the full matrix. If $g_b\sup_Q\|\Pi(Q)\|<\mu_b^2$, the inverse exists at every transfer by the convergent geometric series for the perturbation of the bare inverse. This solves a linear screening problem with fixed probe mass and fixed Pauli–Villars scale. The probe determinant has not been used to reweight the geometry in this polarization, and the self-consistent microscopic gap remains open (DS-G99e).

## Flat matrix check

<!-- CLAIMS: C-008 -->
For $E=I$, $A_\mu=0$, $m=0.7$, $M=2.5$, and $Q=(2\pi,0,0,0)$, write $p'=p+Q$, where $p\in 2\pi\mathbb Z^4$. The entry in direction $\mu$ of the flat polarization is minus the sum over $p,j$ of
$$
4c_j\,\frac{m_j^2+p'\cdot p-2p'_\mu p_\mu}{(m_j^2+|p'|^2)(m_j^2+|p|^2)} .
$$
The trace follows by multiplying the two free Dirac resolvents with the two probe vertices. The four-mass difference decays as $O(|p|^{-8})$ by the third derivative in $m_j^2$. At Fourier cube radius $20$, the transverse entry is approximately $0.006186592478$ and the longitudinal entry is approximately $-2.7614\times10^{-8}$. The latter tends to zero by the exact Ward identity. At that truncation the transverse screened scalar with $\mu_b=1$, $g_b=0.2$ is approximately $0.024703767903$. These finite-cube benchmarks concern the flat case (DS-G99e).
