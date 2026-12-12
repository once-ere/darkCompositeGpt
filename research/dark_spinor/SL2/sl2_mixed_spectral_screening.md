# The amplitude and vector contribution to screening at all finite transfers

## Definition and sign

<!-- CLAIMS: C-001 -->
Work in the flat Euclidean reference with fermion mass $m>0$, unit vector charge, and $N$ identical fermion components. The real amplitude field is the variation in the scalar mass direction. Let $D_\sigma(s)$ and $D_T(s)$ be its prescribed covariance and the scalar transverse vector covariance at squared momentum $s$. These are integrals of $1/(s+\nu)$ against positive measures in squared spectral mass $\nu$. The amplitude measure has a gap at $4m^2$. The vector measure has an atom of mass $100$ at $\nu=0$ for the stated reference. Let $P_Q=I-QQ^\mathsf T/|Q|^2$ for $Q\ne0$, the orthogonal projection onto the three-dimensional subspace perpendicular to Euclidean momentum $Q$. Define $T(Q,K)$ as the real matrix of the per-component third effective-action derivative with vector momenta $Q,K$ and amplitude momentum $-Q-K$. Both vector directions obey a Ward identity, $Q^\mathsf T T=0$ and $TK=0$. The analogous phase derivative vanishes because the real determinant action is even in the phase field (DS-B99q, DS-B98e, DS-B98f).

<!-- CLAIMS: C-002 -->
Use the leading action with separate pair and vector matching terms, so the only mixed amplitude–vector cubic term comes from the matter determinant. For the amplitude and vector blocks of the Gaussian fluctuation determinant, the two possible block orders cancel the factor of one half. The two probe modes are paired at $Q$ and $-Q$ as required for a real perturbation. The result for the scalar transverse inverse covariance, before dividing by $N$, is
$$
\Delta K_T(Q)=-\int_{\mathbb R^4}\frac{d^4K}{(2\pi)^4}\,
 D_\sigma(|Q+K|^2)D_T(|K|^2)\,
 \frac{\operatorname{tr}(P_Q T(Q,K)P_K T(Q,K)^\mathsf T)}{3}.
$$

<!-- CLAIMS: C-003 -->
In detail the minus sign comes from differentiating $\frac12\operatorname{Tr}\log\mathcal H(A)$ twice, where $\mathcal H(A)$ is the Hessian of the leading action for boson fluctuations in the vector background. The term of interest is minus one half the trace of two Hessian derivatives alternating with two inverse Hessians. The Ward identities allow $P_K$ to be omitted inside the trace for $K\ne0$. Therefore the trace is a sum of squares of matrix entries in an orthonormal basis. The zero-amplitude-momentum entry at $K=-Q$ is nonzero on the transverse subspace for $Q\ne0$. The weight factors are positive and the triangle is continuous, which gives strict negativity for $Q\ne0$. At $Q=0$ the projector itself is undefined. The triangle vanishes there, and the continuous extension of the correction is zero. The difference estimate below is proportional to $|Q|$ locally, which gives $\Delta K_T(Q)=O(|Q|^2)$ (DS-B98e, DS-B98f).

## Removal of the loop cutoff

<!-- CLAIMS: C-004 -->
Write $k=|K|$. In the per-component triangle, let $x,y,z\ge0$, $x+y+z=1$, be the three Feynman weights. Define
$$
h(Q,K)=xy|Q+K|^2+xz k^2+yz|Q|^2,\qquad d=m^2+h(Q,K).
$$

<!-- CLAIMS: C-005 -->
For the first cyclic orientation, shift the three fermion momenta by $a=yQ+(1-x)K$, $b=-(1-y)Q-xK$, and $c=yQ-xK$. Define
$$
U_{\mu\nu}=(a\cdot b-a\cdot c-b\cdot c+h)\delta_{\mu\nu}
    -a_\mu b_\nu+a_\nu b_\mu+(a+b)_\mu c_\nu+(a+b)_\nu c_\mu .
$$

<!-- CLAIMS: C-006 -->
The second cyclic orientation is obtained by swapping both vector labels and interchanging $x,y$. The three shifts then transform to $(-b,-a,-c)$, leaving the transposed integrand equal to the first. The full triangle is $-m/(2\pi^2)$ times the simplex integral of $U/d$ (DS-B98e, DS-B98f).

<!-- CLAIMS: C-007 -->
At $Q=0$ write $d_0=m^2+x(1-x)k^2$ and $U_0=x(1-2x)(k^2 I-2KK^\mathsf T)$. The simplex integral of $U_0/d_0$ vanishes by $x\mapsto1-x$ after integrating over $y$. Subtract this zero integral by using the exact integrand
$$
\frac{(U-U_0)-U_0(h-h(0,K))/d_0}{d}.
$$

<!-- CLAIMS: C-008 -->
For fixed $Q$ the first difference in the numerator is $O_Q(1+k)$, where $O_Q$ permits a constant depending on $Q$ and $m$. Since $h-h(0,K)=y(1-y)|Q|^2+2xy\,Q\cdot K$ and $y\le1-x$, the second term is also $O_Q(1+k)$. Indeed $|U_0|\le C xk^2$, and the factor $x(1-x)k^2$ from the product is bounded by $d_0$. If $k\ge2|Q|$, then $d\ge m^2+\tfrac14x(1-x)k^2$. The simplex integral of its reciprocal is $O((1+\log k)/k^2)$ as $k\to\infty$, by splitting at $x=1/2$ and integrating the elementary endpoint denominators. Consequently $T=O_Q((1+\log k)/k)$. The same bound holds uniformly for each heavy Pauli–Villars term by replacing $m^2$ in the denominators with any $M^2\ge m^2$ and keeping the common numerator prefactor $m$ (DS-B98e, DS-B98f).

<!-- CLAIMS: C-009 -->
The spectral measures have finite total mass. Their continuous densities in $d\log\nu$ decay as $O((1+\log\nu)^{-2})$ at infinity. The product of covariances is therefore $O(k^{-4})$ at fixed $Q$ as $k\to\infty$. The four-dimensional radial bound is a constant times $(1+\log k)^2/k^3$, which is integrable at infinity. Near $K=0$ the vector covariance grows no faster than $|K|^{-2}$, an integrable singularity in four dimensions. The amplitude covariance is bounded at $K=-Q$ by its positive mass threshold. These estimates give absolute convergence at each finite $Q$ and allow removal of both the outer momentum cutoff and the common Pauli–Villars mass regulator by dominated convergence with the leading covariances held fixed. No additional subtraction is needed for the existence of this particular integral (DS-B99q, DS-B98f).

## Reference calculation

<!-- CLAIMS: C-010 -->
Set $m=0.5$ and use the prescribed positive spectra from amplitude curvature $0.05$, phase slope $0.02$, and vector slope $0.01$. For replay define $\ell=\log(\nu/(4m^2))\ge0$, $\beta=(1-e^{-\ell})^{1/2}$, $L=\ell+2\log(1+\beta)$, and $v=\beta-\beta^3/3$. The continuous parts of the amplitude and vector measures have densities $I_j/[\pi(R_j^2+I_j^2)]$ in $d\ell$, where
$$
\begin{aligned}
R_\sigma &= 0.02-0.05e^{-\ell}-\beta^2(-2+\beta L)/(8\pi^2),
 & I_\sigma &=\beta^3/(8\pi),\\
R_T &=0.01-(-16/9+2\beta^2/3+vL)/(8\pi^2),
 & I_T &=v/(8\pi).
\end{aligned}
$$

<!-- CLAIMS: C-011 -->
Add a point of weight $100$ at $\nu=0$ only to the vector measure (DS-B99q, DS-B98f).

<!-- CLAIMS: C-012 -->
Put $Q=q e_4$ and $K=k(\sin\theta\,e_1+\cos\theta\,e_4)$ using axial symmetry in the first three coordinates. The rotation-integrated measure is $k^3\sin^2\theta\,dk\,d\theta/(4\pi^3)$. The projected trace divided by three is $(T_{11}^2+T_{14}^2+2T_{22}^2)/3$ because $T_{33}=T_{22}$ and the other transverse entries vanish. Rust integrates the whole semi-infinite radial domain. The full correction is approximately $-0.0183195704$ at $q=1$ and $-0.0449393273$ at $q=2$. Independent Wolfram integration over $k<2$ yields approximately $-0.002612950596$ and $-0.003266240780$, respectively, agreeing with the Rust integrals over the same ball. These numbers evaluate one correction with two closed fermion loops. The full gap, screening and vertex must also account for saddle shifts and other coupled contributions (DS-B99q, DS-B98b, DS-B98f).
