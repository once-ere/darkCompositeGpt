# SL2 damping under subdivision of a fluctuating Lorentz link

## Coarse link and the two fine links

<!-- CLAIMS: C-001 -->
Use $\mathrm{SL}(2,\mathbb C)$, the complex two-by-two determinant-one group, with the Lorentz representation $L$ on real four-vectors. Let $\eta=\operatorname{diag}(1,-1,-1,-1)$ and write $x\cdot y=x^{\mathsf T}\eta y$. The group preserves that product and future timelike orientation. Integrate the coframes, the invertible matrices that map coordinate components to local Lorentz components, over bounded nondegenerate metric data in local time gauge. In this gauge the unit timelike column at every vertex is $u=(1,0,0,0)$. For a link $W$ let $D_\epsilon(W)=\exp[-\epsilon u\cdot L(W)u]$ be the positive damping factor. Normalize Haar measure $dH$ to radial density $\sinh^2r\,dr$ and angular factors of mass one, where $r$ is the nonnegative link boost rapidity (DS-G97f, DS-G97m, DS-G97n).

<!-- CLAIMS: C-002 -->
Subdivide one coarse link $V$ into consecutive fine links $U_1,U_2$ with $V=U_1U_2$. Prescribe the fine action to be the coarse interacting action evaluated on the product. The inserted bivalent vertex touches only these two edges. Its coframe has no separate action term in this comparison, and its metric integral contributes a finite constant, normalized to one. The remaining link and coframe integrations can fluctuate as before. For damping parameters $\epsilon_1,\epsilon_2>0$ on the fine edges, Haar invariance yields the induced density relative to coarse Haar measure,
$$
C_{\epsilon_1,\epsilon_2}(V)
 = \int D_{\epsilon_1}(U)D_{\epsilon_2}(U^{-1}V)\,dH(U).
$$
The common real plaquette action multiplies this density by the same phase as on the coarse graph. This subdivision tests a prescribed multiplication of link variables with the action pulled back unchanged (DS-G97n).

## Exact integral

<!-- CLAIMS: C-003 -->
Let $v=L(V)u$ and $n=L(U)u$. The first damping depends on $u\cdot n$ and the second on $v\cdot n$. The integrand therefore depends on the intermediate unit timelike vector $n$ through $\exp[-(\epsilon_1 u+\epsilon_2 v)\cdot n]$. The stabilizer rotations of $u$ have compact measure of mass one, leaving the invariant measure on future unit timelike vectors. Let $r\geq0$ satisfy $\cosh r=u\cdot v$. The vector $\epsilon_1 u+\epsilon_2 v$ is future timelike with length
$$
\lambda=\sqrt{\epsilon_1^2+\epsilon_2^2+2\epsilon_1\epsilon_2\cosh r}.
$$
Changing to its rest frame preserves that invariant measure. Therefore
$$
 C_{\epsilon_1,\epsilon_2}(V)=J_\lambda,\qquad
 J_\lambda=\int_0^\infty \sinh^2 t\,e^{-\lambda\cosh t}\,dt
          =K_1(\lambda)/\lambda,
$$
where $t$ is the intermediate boost rapidity and $K_1$ the modified Bessel function of the second kind of order one. Both implementations compare this result with direct quadrature over $t$ after averaging the intermediate boost direction (DS-G97d, DS-G97n).

## Compact-test limit under subdivision

<!-- CLAIMS: C-004 -->
Put $s=\epsilon_1+\epsilon_2$ and $\rho=\epsilon_1/s$. Then $\lambda^2=s^2[1+2\rho(1-\rho)(\cosh r-1)]$. As $s\to0^+$ with $\rho\to\rho_0\in[0,1]$, the rescaled density tends to
$$
s^2 C_{\epsilon_1,\epsilon_2}(V)\longrightarrow H_{\rho_0}(r)=\frac{1}{1+2\rho_0(1-\rho_0)(\cosh r-1)}.
$$
The convergence is uniform in any bounded interval of $r$, because $\lambda$ tends uniformly to zero there and $\lambda K_1(\lambda)\to1$. The bound and the shared phase allow this limit inside any compactly supported coarse observable after the fluctuating coframes and other coarse links are included. Equal damping gives $H_{1/2}(r)=1/\cosh^2(r/2)$, about $0.41997434$ at $r=2$. The direct coarse prescription has damping-free density one relative to Haar measure. No choice of an overall scalar can make the equal-damping fine density agree with that coarse density on all compact tests. To see this, use the conjugate phase times a nonnegative continuous bump with positive coarse integral. The ratio of the scalar to $s^2$ would have to tend to the reciprocal of the bump average of $H_{1/2}$. Bumps near $r=0$ and $r=2$ give different averages (DS-G97m, DS-G97n).

<!-- CLAIMS: C-005 -->
If both fine damping parameters tend to zero with $\rho_0=0$ or $1$, the same rescaling gives $H_{\rho_0}(r)=1$ on compact tests. The plotted asymmetric example uses $\epsilon_1=s^2$ and $\epsilon_2=s(1-s)$. When the remaining link dampings also vanish, this recovers the coarse undamped compact-test rule for this subdivision and pullback action. The rescaling and the limiting density are defined on a single subdivided edge. Compatibility for genuine four-dimensional cell refinement, with new curvature and matter terms, and the interacting quantum continuum limit are NOT COMPUTED here (DS-G97n).
