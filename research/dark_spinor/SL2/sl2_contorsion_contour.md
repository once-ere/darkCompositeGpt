# A contorsion integration contour with fluctuating coframes

## The auxiliary Einstein–Cartan integral

<!-- CLAIMS: C-001 -->
Let $\mathcal U=[0,1]^4$ be a coordinate box and let $e^a{}_\mu(x)$ be a real coframe, an invertible matrix mapping coordinate components into an orthonormal Lorentz frame. The determinant $v(x)=\det e(x)$ is positive, and $\eta=\operatorname{diag}(1,-1,-1,-1)$ is the Lorentz metric. Draw the coframe from a prescribed probability law on continuous coframes with $v$ bounded above and away from zero uniformly on its support. For smooth coframes, contorsion is the difference of the Lorentz connection and the torsion-free connection of the coframe. Let $k$ be its 24 independent real frame components, with each pair of antisymmetric connection indices included once. Use the Einstein–Cartan convention in which the curvature scalar is minus the contraction of the connection commutator. At fixed boundary data the contorsion action density per invariant volume is $k^{\mathsf T}Hk/2+f^{\mathsf T}k$, with real source $f$. The invertible real symmetric matrix $H$ is independent of the coframe in these components. For gravitational coupling $\kappa>0$ its eigenvalues are $-2,-1,1,2$ divided by $\kappa$, with multiplicities $4,8,8,4$. This algebraic part can be extended to the prescribed continuous coframes because it contains only the coframe determinant and no coframe derivatives (DS-G97g, DS-G97v).

<!-- CLAIMS: C-002 -->
For a cell of side $h$ and center $x$, set $s_x=h^4v(x)$. Define $\operatorname{sgn}H$ by the signs of its eigenvalues and $|H|$ by their absolute values. Set
$$
 T=\exp\bigl(i\pi\operatorname{sgn}H/4\bigr)|H|^{-1/2}.
$$
In the finite-dimensional Gaussian integral use the contour $k=s_x^{-1/2}Tw$ with $w\in\mathbb R^{24}$, and divide by the zero-source Gaussian integral at the same coframe. Diagonalization gives $T^{\mathsf T}HT=iI$, where $I$ is the $24\times24$ identity, and $TT^{\mathsf T}=iH^{-1}$. The real part of the exponent on this contour is a negative Gaussian quadratic plus a linear term. This makes the integral absolutely convergent for every fixed $f$. The contour Jacobian has no net phase because the Hessian has twelve positive and twelve negative eigenvalues. Dividing by the zero-source integral cancels the coframe-dependent Jacobian $s_x^{-12}$. The normalized measure in $w$ is the real standard Gaussian measure, and its holomorphic source expectation is
$$
 \mathbb E_w e^{i s_x f(x)^{\mathsf T}k}
 =\exp\!\left[-\frac{i s_x}{2}f(x)^{\mathsf T}H^{-1}f(x)\right].
$$
This equals the normalized real-axis Fresnel integral obtained by first inserting positive Gaussian damping and then removing it at fixed cell volume. The conditional normalization specifies a measure choice when the coframe fluctuates. No leftover factor of $v(x)^{-12}$ is included in the coframe law (DS-G97g, DS-G97v).

## Refinement as a random distribution

<!-- CLAIMS: C-003 -->
Let $W$ be real 24-component white noise for coordinate Lebesgue measure, independent of the coframe. This means that for real square-integrable test vectors $g,g'$ the centered Gaussian variables $W(g)$ have covariance $\int_{\mathcal U}g^{\mathsf T}g'\,d^4x$. Use the same $W$ for all meshes. Its components integrated over disjoint cells and divided by $h^2$ are independent standard Gaussian vectors. Assign these vectors to $w$ in the contour construction. The resulting contorsion field is a complex random distribution tested by $f$ with volume weight $v\,d^4x$. On the lattice the weighted test is $\sum_x s_x f(x)^{\mathsf T}k_x$. It is $W$ applied to the piecewise constant test $\sqrt{v(x)}T^{\mathsf T}f(x)$ at each cell center, with complex linear extension of $W$. The continuum test is $W(\sqrt{v}\,T^{\mathsf T}f)$. The mean absolute square of the difference is the squared Lebesgue $L^2$ norm of the difference of these vector tests. For continuous $f$ this norm tends to zero for each coframe and also after averaging over coframes by the uniform volume bound. The same argument works for finite collections of tests. In particular the conditional holomorphic covariance of the two continuum tests is $i\int_{\mathcal U} v f^{\mathsf T}H^{-1}f'\,d^4x$ (DS-G97v).

<!-- CLAIMS: C-004 -->
For real sources the conditional expectation has absolute value one. Thus after averaging over the coframe probability, the coupled continuum generating functional is
$$
 \mathcal Z[f]=\mathbb E_e\exp\!\left[-\frac{i}{2}\int_{\mathcal U}
 v(x) f(x)^{\mathsf T}H^{-1} f(x)\,d^4x\right].
$$
The dominated convergence statement uses the conditional expectation after Gaussian integration. It does not require a uniform bound on the modulus of the source insertion before that integration (DS-G97g, DS-G97v).

## A fluctuating example and its scope

<!-- CLAIMS: C-005 -->
Take $e(x)=(1+u t)I_4$ with coordinate time $t=x^0\in[0,1]$, coframe amplitude $u$ uniform on $[-1/10,1/10]$, and $I_4$ the four-dimensional identity. Take only the algebraic contorsion action and axial source, with $\kappa=1$, external frame current $J^0=1+t$, and $J^i=0$ for $i=1,2,3$. The Einstein–Cartan spin source gives $-f^{\mathsf T}H^{-1}f/2=(3\kappa/16)\eta_{ab}J^aJ^b$ with the Lorentz indices summed. Integrating over the box, the continuum phase at fixed $u$ is
$$
 \frac{7}{16}+\frac{17u}{16}+\frac{93u^2}{80}+\frac{49u^3}{80}+\frac{71u^4}{560}.
$$
Averaging its exponential over $u$ gives $\mathcal Z[f]\simeq0.902449141428+0.426368630567i$. Rust compares time-cell midpoint sums to polynomial integration. Wolfram independently integrates the polynomial and coframe amplitude. The midpoint error falls quadratically with the cell side in this example (DS-G97g, DS-G97v).

<!-- CLAIMS: C-006 -->
![Refinement error of the coframe-averaged axial source factor.](sl2_contorsion_contour_figure.pdf)

<!-- CLAIMS: C-007 -->
The construction gives a joint contour law for contorsion and prescribed continuous coframes and the induced quadratic axial-source functional averaged over prescribed coframes. It starts with the auxiliary part of the continuum Einstein–Cartan action after the connection has been split. Equivalence to the group-valued lattice integral and the interacting continuum for the propagating coframe degrees of freedom remain NOT COMPUTED.
