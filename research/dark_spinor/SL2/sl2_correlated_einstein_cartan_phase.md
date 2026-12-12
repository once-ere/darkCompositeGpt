# Einstein–Cartan phase on a correlated four-dimensional SL2 measure

## Gauge variables and plaquette curvature

<!-- CLAIMS: C-001 -->
On the unit four-torus use the spacelike coframe chart $E=\left(\begin{smallmatrix}e^l&u^{\mathsf T}T\\0&T\end{smallmatrix}\right)$, where $l\in\mathbb R$, $u=z/\sqrt{1+|z|^2}$ for $z\in\mathbb R^3$, and $T$ is upper triangular with positive diagonal. The coframe is the set of one-forms $E^a{}_\mu dx^\mu$. Write $v=\det E$ and $e_a^\mu=(E^{-1})^\mu{}_a$. With $\eta=\operatorname{diag}(1,-1,-1,-1)$ the first column is timelike and the spatial metric block is negative definite. The gauge chart applies to global spin orbits admitting the representative. The coordinates of the coframe and all real components of the four complex traceless connection matrices $A_\mu$ have independent real Gaussian Fourier series with variances $(1+4\pi^2|k|^2)^{-8}$ at $k\in\mathbb Z^4$. The expected absolute coefficients, weighted by $(1+|k|)^2$, are summable. Thus the series converge almost surely in the twice continuously differentiable norm. Let $\mathbb E_0$ denote expectation under this reference (DS-G99a, DS-G99b).

<!-- CLAIMS: C-002 -->
At Fourier cutoff and mesh spacing $h$, form the exact transport of the truncated field on each edge by $\dot U=-A_\mu\dot x^\mu U$ with the identity as initial condition. At site $x$, let $P_{\mu\nu,h}$ be the square transport along $+\mu,+\nu,-\mu,-\nu$ in that order. Put $F_{\mu\nu}=\partial_\mu A_\nu-\partial_\nu A_\mu+[A_\mu,A_\nu]$, with the bracket the matrix commutator. The expansion gives $P_{\mu\nu,h}=I-h^2 F_{\mu\nu}(x)+O(h^3)$ for the truncated field. The first-order line integral is minus the coordinate curl. For constant connection matrices the quadratic transport contribution is the commutator $[A_\nu,A_\mu]$. Taylor expansion of the connection to first order and of the transport integral to second order bounds the remainder by $h^3$ times a constant uniform along sequences bounded in the twice continuously differentiable norm. Hence the base-point covariant lattice curvature $-(P_{\mu\nu,h}-P_{\mu\nu,h}^{-1})/(2h^2)$ approaches $F_{\mu\nu}$ uniformly on the grids as all cutoffs are removed. Its trace is zero because a determinant-one two-by-two matrix and its inverse have equal trace (DS-G99b).

## Curvature contraction and normalization

<!-- CLAIMS: C-003 -->
For a traceless matrix $f$ let $L(f)$ be the real linear action $X\mapsto fX+Xf^\dagger$ in the Hermitian matrix basis $I,\sigma_1,\sigma_2,\sigma_3$, where $\sigma_i$ are the Pauli matrices. Preservation of $\det X$ under $X\mapsto gXg^\dagger$ for $\det g=1$ makes $L(f)$ Lorentz skew. Write $F_{ab}=\sum_{\mu,\nu}e_a^\mu e_b^\nu F_{\mu\nu}$. The Einstein–Cartan curvature integral, the positive curvature action measured in the chosen coframe gauge, and the volume are defined by (DS-G99b)
$$
\mathcal R=\int v\sum_{a,b,c}L(F_{ab})^a{}_c\eta^{cb}\,d^4x,\quad
\mathcal I=\int v\sum_{a<b}\operatorname{tr}(F_{ab}^\dagger F_{ab})\,d^4x,\quad
V=\int v\,d^4x.
$$

<!-- CLAIMS: C-004 -->
The scalar contraction defines the curvature sign convention. Antisymmetry in $a,b$ of both $F_{ab}$ and the raised Lorentz entries reduces the integrand to twice the sum over $a<b$. For $f=(q+i r)\cdot\boldsymbol\sigma$ with $q,r\in\mathbb R^3$, each selected raised entry of $L(f)$ is plus or minus twice a component of $q$ or $r$. This has magnitude at most $\sqrt{2}\|f\|_F$, where $\|f\|_F^2=\operatorname{tr}f^\dagger f=2(|q|^2+|r|^2)$. Cauchy–Schwarz over the six planes and then over the volume gives $|\mathcal R|\le 4\sqrt3\sqrt{V\mathcal I}$. The same bound holds for the grid integrals built from lattice plaquettes (DS-G99b).

<!-- CLAIMS: C-005 -->
Take positive real modulus coefficients $\lambda,\kappa$ and real phase coefficients $\alpha,\xi$. Set
$$
W_{\alpha,\xi}=\exp[-\lambda V-\kappa\mathcal I+i\alpha\mathcal R-i\xi V],
\qquad Z(\alpha,\xi)=\mathbb E_0 W_{\alpha,\xi}.
$$
With $Z_0=Z(0,0)>0$, the curvature bound and the scalar maxima of $x e^{-\lambda x}$ and $\sqrt{x}e^{-\lambda x}$ for $x\ge0$ give
$$
|Z(\alpha,\xi)-Z_0|\le \frac{4\sqrt3|\alpha|}{2e\sqrt{\lambda\kappa}}+\frac{|\xi|}{e\lambda},
$$
where $e$ is Euler's number. In particular the complex normalizer is nonzero near zero phase (DS-G99b).

<!-- CLAIMS: C-006 -->
The normalizer is holomorphic for complex phase parameters satisfying $|\operatorname{Im}\xi|+24|\operatorname{Im}\alpha|^2/\kappa<\lambda$. The mixed exponential term is bounded using $4\sqrt3|\operatorname{Im}\alpha|\sqrt{V\mathcal I}\le\kappa\mathcal I/2+24|\operatorname{Im}\alpha|^2 V/\kappa$. On each compact subset of the indicated open domain the resulting exponential dominance also bounds every differentiated weight, which contains only additional polynomial powers of $V$ and $\mathcal I$. Along each real ray from zero the zeros of the continuum normalizer are isolated, by the identity theorem and $Z(0,0)>0$ (DS-G99b).

## The normalized continuum phase and Wilson traces

<!-- CLAIMS: C-007 -->
At the mesh replace each integral by the grid sum with weight $h^4$, using the lattice curvature in both curvature terms. Uniform convergence along the joint mesh and Fourier refinement gives convergence of all three grid sums almost surely under the common Gaussian reference. At real phase parameters the weights have modulus at most one. For every real pair $(\alpha,\xi)$ with $Z(\alpha,\xi)\ne0$, the normalizers converge and the normalized densities converge in $L^1$ on the common probability space. The full limiting complex measure has total variation $Z_0/|Z(\alpha,\xi)|$, and the finite-cutoff norms converge to that value. The Wilson traces, defined as traces of closed-path transports, converge for fixed paths by the transport integral equation and uniform convergence of the connection. Their marginals are tight in absolute variation because the normalized weights are uniformly bounded and the traces converge almost surely. This retains the positive curvature and volume actions and the high-derivative reference. The statement establishes the Einstein–Cartan phase within that correlated model (DS-G99a, DS-G99b).

<!-- CLAIMS: C-008 -->
For a sign check use the identity coframe and constant $A_1=0.8\sigma_1$, $A_2=1.1\sigma_2$, $A_0=A_3=0$. The only independent curvature plane is $F_{12}=2i(0.8)(1.1)\sigma_3$. Its contribution gives $\mathcal R=-7.04$ and $\mathcal I=6.1952$. At $\alpha=0.01,\xi=0.02$ the phase of this configuration is $-0.0904$. Both implementations check a single configuration (DS-G99b).
