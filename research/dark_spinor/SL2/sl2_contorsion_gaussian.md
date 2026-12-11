# The oscillatory contorsion integral in SL2 Einstein–Cartan theory

## Variables and integration measure

<!-- CLAIMS: C-001 -->
Fix an oriented, invertible coframe $e^a{}_\mu$ on a bounded coordinate region, where $a,\mu\in\{0,1,2,3\}$. A coframe is a basis of one-forms at each point. Let $v=\det(e^a{}_\mu)>0$, $\eta=\operatorname{diag}(1,-1,-1,-1)$, and $\kappa_{\mathrm{grav}}=8\pi G_N>0$, with $G_N$ Newton's constant. Contorsion is the difference $K$ between the independent Lorentz connection and the torsion-free connection of the coframe. Write all frame indices of $K_{abc}$ as lower indices, with derivative index $a$ first and $K_{abc}=-K_{acb}$. Let $k\in\mathbb R^{24}$ list the independent entries with $b<c$ (DS-G97e).

<!-- CLAIMS: C-002 -->
Use the Einstein–Cartan sign convention in which the gravitational scalar is minus the contraction of the curvature of the connection commutator. At fixed boundary data its quadratic contorsion contribution per unit coframe volume is $-R_{\rm quad}/(2\kappa_{\mathrm{grav}})$, with
$$
R_{\rm quad}=\sum_{a,b,c=0}^3
 \eta^{aa}\eta^{bb}\eta^{cc}(K_{aac}K_{bcb}-K_{bac}K_{acb}).
$$
Use a real external axial current $J^d$, with $J_d=\sum_{e=0}^3\eta_{de}J^e$. Let $\varepsilon_{abcd}$ be the alternating tensor with $\varepsilon_{0123}=1$, and raise its indices with $\eta$. The linear source term per unit coframe volume is $\sum_{a,b,c,d}K_{abc}\varepsilon^{abcd}J_d/4$. Define the symmetric Hessian matrix $H$ and the linear coefficient vector $\ell(J)$ by writing the sum of these two terms as $k^{\mathsf T}Hk/2+\ell(J)^{\mathsf T}k$. In the given coordinates, $H$ has eigenvalues $-2,-1,1,2$ divided by $\kappa_{\mathrm{grav}}$, with multiplicities $4,8,8,4$. The algebraic identity for the linear coefficient is (DS-G97e, DS-G97g)
$$
-\frac12\ell(J)^{\mathsf T}H^{-1}\ell(J)
=\frac{3\kappa_{\mathrm{grav}}}{16}\sum_{a,b=0}^3\eta_{ab}J^aJ^b .
$$

## Removal of positive Gaussian damping

<!-- CLAIMS: C-003 -->
Discretize this algebraic part of the action by cells of coordinate spacing $a_{\mathrm{lat}}>0$. For a cell with volume factor $v$ put $s=a_{\mathrm{lat}}^4v>0$. Define the integral with frame-component Lebesgue measure $d^{24}k$ and damping $\epsilon>0$ by
$$
Z_{s,\epsilon}[J]=\int_{\mathbb R^{24}}
 \exp\!\left[-\epsilon k^{\mathsf T}k+
 is\left(\frac12k^{\mathsf T}Hk+\ell(J)^{\mathsf T}k\right)\right]d^{24}k .
$$
Let $I_{24}$ be the identity and $Q_{s,\epsilon}=2\epsilon I_{24}-isH$. Diagonalizing $H$ gives Gaussian integrals whose square-root branches are fixed by positive real part at $\epsilon>0$. The pairs of opposite eigenvalues give (DS-G97g)
$$
Z_{s,\epsilon}[0]=
\frac{(2\pi)^{12}}
 {(4\epsilon^2+s^2/\kappa_{\mathrm{grav}}^2)^4
  (4\epsilon^2+4s^2/\kappa_{\mathrm{grav}}^2)^2},
\qquad
\frac{Z_{s,\epsilon}[J]}{Z_{s,\epsilon}[0]}
=\exp\!\left[-\frac{s^2}{2}\ell(J)^{\mathsf T}Q_{s,\epsilon}^{-1}\ell(J)\right].
$$
At fixed $s$, the first expression tends to $(2\pi)^{12}\kappa_{\mathrm{grav}}^{12}/(16s^{12})$ as $\epsilon\to0^+$. The second tends to the exponential of $is$ times the local axial-current term above. The 12 positive and 12 negative eigenvalues cancel the phases of the individual Fresnel integrals. For the undamped limit, an invertible real change of variables transforms the quadratic form by congruence, preserving its inertia, and the Gaussian determinant transforms with the Lebesgue Jacobian. In particular this limit is invariant under a local proper Lorentz frame transformation, whose induced action on $\mathbb R^4\otimes\bigwedge^2\mathbb R^4$ has determinant one. The positive damping defined by $k^{\mathsf T}k$ is tied to the chosen frame coordinates (DS-G97b, DS-G97g).

<!-- CLAIMS: C-004 -->
If the integration measure is instead Lebesgue measure on the 24 coordinate components $K_{\mu bc}=\sum_a e^a{}_\mu K_{abc}$, the Jacobian is $v^6$, one factor $v$ for each of the six antisymmetric pairs $b<c$. The unnormalized result then contains a coframe factor $v^{-6}$ after removal of factors depending only on $a_{\mathrm{lat}}$ and $\kappa_{\mathrm{grav}}$. With frame-component Lebesgue measure the corresponding factor is $v^{-12}$. This choice of measure matters for subsequent integration over the coframe. In the ratio at fixed coframe either factor cancels (DS-G97g).

## Continuum limit for smooth external sources

<!-- CLAIMS: C-005 -->
Let $\mathcal U$ be a bounded coordinate rectangle tiled by the cells, and evaluate a smooth fixed coframe and smooth real external current at the cell centers. Assume the coframe and current extend continuously to the closure and that $v$ is bounded away from zero there. Set $\epsilon_x=s_x r(a_{\mathrm{lat}})$ in each cell, where $r(a_{\mathrm{lat}})>0$ and $r(a_{\mathrm{lat}})\to0$ as $a_{\mathrm{lat}}\to0^+$. Then $Q_{s_x,\epsilon_x}^{-1}=s_x^{-1}(2r I_{24}-iH)^{-1}$. Since $H$ is invertible, the difference between $(2r I_{24}-iH)^{-1}$ and $iH^{-1}$ is $O(r)$ in operator norm. The summed error in the exponent is bounded by a constant times $r\sum_x s_x\|\ell(J_x)\|_2^2$. The sum stays bounded. Thus the product of normalized cell integrals converges to the Riemann integral in the exponent (DS-G97g)
$$
\lim_{a_{\mathrm{lat}}\to0^+}\prod_x\frac{Z_{s_x,\epsilon_x}[J_x]}{Z_{s_x,\epsilon_x}[0]}
=\exp\!\left[
i\frac{3\kappa_{\mathrm{grav}}}{16}\int_{\mathcal U}
 v(x)\sum_{a,b=0}^3\eta_{ab}J^a(x)J^b(x)\,d^4x
\right].
$$
For $\mathcal U=[0,1]^4$, $\kappa_{\mathrm{grav}}=1$, $v(x)=1+x^1$, $J^0(x)=1+x^1$, $J^i(x)=0$ for $i=1,2,3$, and $r=a_{\mathrm{lat}}^2$, the continuum phase is $45/64$. At $a_{\mathrm{lat}}=1/64$ the finite phase is approximately $0.703107792$ and the logarithm of the modulus is approximately $-0.000171657$. The two implementations evaluate the same cell ratio by different matrix methods (DS-G97g).

<!-- CLAIMS: C-006 -->
The lattice here discretizes the quadratic auxiliary part after decomposition of the continuum connection. The result establishes the oscillatory integral and a continuum limit conditional on an external coframe and current. Equivalence to integration over noncompact group-valued links at finite spacing, integration over fluctuating coframes, and the full interacting quantum continuum limit remain NOT COMPUTED.
