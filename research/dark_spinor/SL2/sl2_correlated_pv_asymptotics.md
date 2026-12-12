# Local divergences when the Pauli–Villars scale is removed on correlated geometry

## Resolved determinant and spectral counting

<!-- CLAIMS: C-001 -->
Fix one twice continuously differentiable sample of the correlated coframe and connection on the unit four-torus. The invertible coframe $E^a{}_\mu$ gives the one-forms $E^a{}_\mu dx^\mu$ and positive volume $V=\int\det E\,d^4x$. The Hermitian Euclidean Dirac matrices obey $\{\gamma^a,\gamma^b\}=2\delta^{ab}I$. For the traceless complex connection matrices $A_\mu$ put $B_\mu=\sum_a\gamma^a(E^{-1})^\mu{}_a$, $\Omega_\mu=\operatorname{diag}(A_\mu,-A_\mu^\dagger)$, and take the self-adjoint operator
$$
K_J=-i\sum_\mu\left[B_\mu\partial_\mu+\tfrac12\partial_\mu B_\mu+
\tfrac12(B_\mu\Omega_\mu-\Omega_\mu^\dagger B_\mu)\right]+\sum_\mu B_\mu J_\mu
$$
on periodic four-component spinors, where $J$ is a fixed bounded smooth real source. With probe mass $m>0$ and homogeneous pair intensity $x=\Delta^2\ge0$, define $t=m^2+x>0$. The resolved one-flavor log determinant is
$$
\Phi_M(x)=\tfrac12\operatorname{Tr}\sum_{j=0}^3 c_j\log(K_J^2+t+jM^2),\qquad
(c_0,c_1,c_2,c_3)=(1,-3,3,-1).
$$
Only the combined trace is meant. The finite difference is negative and is of order the inverse cube of the squared eigenvalue at high spectral parameter (DS-G99e, DS-G99h).

<!-- CLAIMS: C-002 -->
Let $N(L)$ count eigenvalues of $K_J^2$ at most $L$, including multiplicity. Its positive principal symbol is $|E^{-\mathsf T}\xi|^2 I$. The leading count is $N(L)\sim V L^2/(8\pi^2)$. To obtain it, compare the quadratic form of $K_J^2$ with the scalar principal form on four spinor components. In $\|\sum_\mu B_\mu\partial_\mu f\|^2$, integration by parts places the antisymmetric part of the principal product on derivatives of the coefficients. The difference from the scalar form is bounded by $\varepsilon$ times that positive form and a constant times $\|f\|^2$ for any $\varepsilon>0$. The same bound absorbs the zeroth-order spin and source terms. Partition the scalar form into small coordinate cubes using Dirichlet and Neumann bracketing. Freezing the positive coefficient on each cube introduces factors tending to one as the cubes shrink. A constant positive quadratic form is the Euclidean Dirichlet or Neumann problem on a linearly transformed parallelepiped. Its leading count is the volume coefficient obtained by Euclidean cube bracketing, since the volume of cubes meeting the boundary tends to zero. Thus the leading phase-space ellipsoid volume is $\det E\,(\pi^2/2)L^2$ at each point. The Fourier density $(2\pi)^{-4}$ and four spinor components give the stated count. In particular $N(L)\le C_E(1+L^2)$ for the fixed sample, with constant $C_E$ allowed to depend on the geometry and source (DS-G99h).

## The three leading scale dependences

<!-- CLAIMS: C-003 -->
For each fixed $x$ and source,
$$
\begin{aligned}
-\Phi_M(x)/M^4&\ \longrightarrow\ a_0 V,\qquad
a_0=\frac{9\log3-12\log2}{16\pi^2},\\
\Phi'_M(x)/M^2&\ \longrightarrow\ a_1 V,\qquad
a_1=\frac{6\log2-3\log3}{8\pi^2},\\
-\Phi''_M(x)/\log(M^2)&\ \longrightarrow\ a_2 V,\qquad
a_2=\frac1{8\pi^2}.
\end{aligned}
$$
Primes are derivatives with respect to $x$. The logarithm is taken in fixed reference units. The limits are uniform for $x$ in bounded sets with $m>0$ fixed (DS-G99h).

<!-- CLAIMS: C-004 -->
For the first two limits, rescale the spectral variable to $y=L/M^2$. By the count above the rescaled measure $M^{-4}dN(M^2 y)$ approaches the measure $V y\,dy/(4\pi^2)$ on fixed positive intervals. With $t/M^2$ retained in the light denominator, the logarithmic difference and the derivative difference are bounded at high $y$ by constants times $y^{-3}$ and $y^{-4}$. At low $y$ their singularities are at worst $\log(1/y)$ and $1/y$. The bound on $N$ controls these tails by summing dyadic shells. The finitely many eigenvalues below one, including any zeros, contribute at most $O(M^{-4}\log M)$ and $O(M^{-2})$ respectively to the normalized limits. The scaled integrals can therefore use $t/M^2\to0$. The radial moment $\int_0^\infty y\sum_j c_j/(y+j)\,dy$ is $\sum_{j=1}^3 c_j j\log j$. Integrating by parts gives $\int_0^\infty y\sum_j c_j\log(y+j)\,dy=\tfrac12\sum_{j=1}^3c_j j^2\log j$. Substituting the coefficients gives $a_0,a_1$ (DS-G99h).

<!-- CLAIMS: C-005 -->
For the second derivative, on $L\le M^2$ the three heavy terms have a bounded trace contribution because their kernels are bounded by a constant times $M^{-4}$. For $L>M^2$ the combined difference of the four inverse squares is bounded by a constant times $M^6/L^5$ by the integral form of the third difference. Integrating it against $dN(L)$ gives a bounded tail. The light term on $L\le M^2$ is $-\tfrac12\int(t+L)^{-2}dN(L)$. Integration by parts and $N(L)\sim VL^2/(8\pi^2)$ give its displayed logarithmic divergence. This reasoning needs only the leading spectral count and controls the leading logarithm, without claiming a finite remainder after subtraction (DS-G99h).

## Necessary changes to the determinant-coupled limit

<!-- CLAIMS: C-006 -->
For a fixed geometry probability reference with $V>0$ almost surely, the unrenormalized determinant weight $\exp(n_f\Phi_M(x))$ tends almost surely to zero for any flavor count $n_f\ge1$. The weights are bounded by one, so the corresponding unrenormalized normalizers tend to zero. The conclusion holds with a bounded positive geometry weight or a bounded real-phase multiplier. To cancel the leading volume term in the samplewise effective action $-n_f\Phi_M$, the action needs a volume counterterm with leading value $-n_f a_0 M^4 V$. This calculation does not decide whether the normalized law with vanishing unrenormalized normalizer converges (DS-G99f, DS-G99h).

<!-- CLAIMS: C-007 -->
For the homogeneous pairing cost $xV/(4G_M)$, stationarity at a fixed target $x_*$ for a fixed background requires a leading tuning $1/(4G_M)\sim n_f a_1 M^2$. This removes only the leading term in the first derivative. The fermion term still gives radial curvature growing as $n_f a_2 V\log(M^2)$. A local pair subtraction with leading value $-\tfrac12 n_f a_2 V\log(M^2)(x-x_*)^2$ in the action would cancel that leading curvature while preserving the derivative at the matching point. These are necessary leading subtractions for finite samplewise responses under this prescription. They do not supply stable remaining counterterms or a newly normalized measure on the fluctuating geometry (DS-G99g, DS-G99h).

<!-- CLAIMS: C-008 -->
The independent flat radial checks give $a_0\approx0.00994052273717$, $a_1\approx0.01093060803506$, and $a_2\approx0.01266514795529$. They use free infinite-volume momentum integrals per unit volume to check the spectral leading coefficients. For $t=0.49$ and $M=1000$ those rescaled integrals give approximately $0.009940517381$, $0.010930517751$, and $0.012419941356$ respectively. No numerical claim about an individual random coframe spectrum is made (DS-G99h).
