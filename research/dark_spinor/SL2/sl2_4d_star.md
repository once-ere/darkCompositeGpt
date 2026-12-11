# Damping of an interior six-plaquette SL2 star under 4D refinement

## Fine geometry and conditional integration

<!-- CLAIMS: C-001 -->
Let $a>0$ be the coarse side length in each of four coordinate directions. Subdivide it into three equal parts per direction, so the fine lattice spacing is $h=a/3$. Label fine vertices by integer four-tuples in $\{0,1,2,3\}^4$ and choose the time link from $x=(1,1,1,1)$ to $(2,1,1,1)$. A plaquette is the ordered transporter product around one elementary face. For each spatial direction $j=1,2,3$ the time link is traversed forward by the time-space plaquette rooted at $x$ and backward by the parallel plaquette rooted at $x-\hat{\boldsymbol j}$, where $\hat{\boldsymbol j}$ is the unit lattice step. There are six such faces. Their existence uses the fine interior of the four-dimensional block (DS-G97p).

<!-- CLAIMS: C-002 -->
Integrate a matrix $V$ on the selected link in $\mathrm{SL}(2,\mathbb C)$, the complex two-by-two group of determinant one, and fix every other transporter to the identity. Use the Einstein–Cartan lattice curvature difference between each oriented plaquette and its inverse, with the minus-commutator curvature convention. The link acts on Lorentz vectors through $L(V)$ by the congruence action on Hermitian two-by-two matrices. At the affected vertices choose coframes of the form $s_y I_4$ with $I_4$ the identity and $s_y>0$. The coframe maps coordinate components to Lorentz components. Its determinant and two inverse factors give weight $s_y^2$ in the curvature term. Set the cosmological term to zero and omit the matter action. For $\gamma=h^2/(2\kappa)$ with $\kappa>0$ the gravitational coupling, the part of the action that depends on $V$ is
$$
 S(V)=\gamma\sum_{j=1}^3(s_x^2-s_{x-\hat{\boldsymbol j}}^2)
 \bigl[L(V)^0{}_j-L(V^{-1})^0{}_j\bigr].
$$
Opposite plaquette orientations produce the differences in coframe weights (DS-G97f, DS-G97h, DS-G97p).

<!-- CLAIMS: C-003 -->
Choose $s_x^2=c$ with a normalized distribution on $[1,3/2]$. Write $d_j=c-s_{x-\hat{\boldsymbol j}}^2$. Sample the vector of the first $k$ differences uniformly in a ball of radius $0<d_0<1$, and set the remaining differences to zero. Here $k$ is one, two, or three. This measure keeps the coframes bounded and uniformly invertible. Let $R=\gamma d_0$ and $g=\gamma|\boldsymbol d|$, the radius of the coefficient vector in the action. Its distribution has density $k g^{k-1}/R^k$ on $0<g<R$. In the time gauge all coframe normals are the same. For positive damping $\epsilon$ the only nonconstant link factor is $e^{-\epsilon\cosh r}$, where $r$ is the boost rapidity of $V$. Divide out the constant damping of the frozen links (DS-G97d, DS-G97h, DS-G97p).

## Exact coframe average and limits

<!-- CLAIMS: C-004 -->
Choose Haar measure, the invariant integration measure of the link group, with radial factor $\sinh^2r\,dr$ and unit-mass angular factors. A spatial rotation aligns the coefficient vector with the first direction without changing the damping or measure. The angular average of the oscillatory phase is $\sin^2(g\sinh r)/(g^2\sinh^2r)$. Let $K_0$ be the modified Bessel function of the second kind of order zero. The single-link result and the coframe-averaged conditional integral are
$$
 I_\epsilon(g)=\frac{K_0(\epsilon)-K_0(\sqrt{\epsilon^2+4g^2})}{2g^2},
 \qquad Z_{\epsilon,k}=\frac{k}{R^k}\int_0^R g^{k-1}I_\epsilon(g)\,dg .
$$
This integrates the interacting six-face phase on the fine graph with the selected link and coframe weights fluctuating (DS-G97h, DS-G97p).

<!-- CLAIMS: C-005 -->
For fixed $R>0$ put $L_\epsilon=\log(1/\epsilon)$. The three leading limits are
$$
 \epsilon Z_{\epsilon,1}\longrightarrow \frac{\pi}{2R},\qquad
 \frac{Z_{\epsilon,2}}{L_\epsilon^2}\longrightarrow\frac{1}{2R^2},\qquad
 \frac{Z_{\epsilon,3}}{L_\epsilon}\longrightarrow\frac{3}{2R^2}.
$$
For $k=1$, set $g=\epsilon b$ and use $\epsilon^2 I_\epsilon(\epsilon b)\to \log(1+4b^2)/(4b^2)$. The same function is an upper bound at positive damping because $tK_1(t)\leq1$ ($K_1$ is the modified Bessel function of order one). It is integrable in $b>0$, with integral $\pi/2$ by integration by parts. For $k=2$, on $\epsilon\leq g\leq R$ the Bessel difference is $\log(g/\epsilon)+O_R(1)$ with a uniformly bounded error, since $K_0(t)+\log t$ is bounded up to a finite endpoint. The logarithm integrated against $dg/g$ contributes $L_\epsilon^2/2$ and the part $0<g<\epsilon$ is bounded. For $k=3$ the factor $g^2$ cancels the denominator. The remaining integral of $K_0(\sqrt{\epsilon^2+4g^2})$ is bounded by the integrable $K_0(2g)$, so only the leading $K_0(\epsilon)$ contributes to the indicated coefficient (DS-G97h, DS-G97p).

<!-- CLAIMS: C-006 -->
For joint removal take $\epsilon\to0^+$ and $R\to0^+$ with the coefficient-radius-to-damping ratio $R/\epsilon\to b$ finite and positive, set $g=Ru$ in the coframe integral. Dominated convergence gives
$$
 \epsilon^2 Z_{\epsilon,k}\longrightarrow k\int_0^1 u^{k-1}
 \frac{\log(1+4b^2u^2)}{4b^2u^2}\,du .
$$
At $u=0$ use the continuous extension of the fraction to one. At $k=3$ this limit is approximately $0.791831$ for $b=1/2$ and $0.280523$ for $b=2$. Both the dependence on coframe fluctuation dimension and dependence on this coefficient-radius-to-damping ratio occur despite all coframes remaining nondegenerate. The figure compares these paths. The calculation conditions the other fine links and uses a prescribed coframe distribution. The joint integration of all fine links and unconstrained coframe shapes, and an interacting continuum limit, are NOT COMPUTED here (DS-G97p).
