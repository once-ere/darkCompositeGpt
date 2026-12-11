# Local finite parts for the Cartan Abel measure

## Regulated marginal

<!-- CLAIMS: C-001 -->
Fix the coframe and action factor $\alpha>0$, and damp all sixteen real components of the auxiliary form by $\exp(-\epsilon\|F\|^2)$ with $\epsilon>0$. Write $F=\begin{pmatrix}B&u\\v^{\mathsf T}&t\end{pmatrix}$ with a real $3\times3$ block $B$, real three-vectors $u,v$, and a real scalar $t$. The norm is the entrywise Euclidean norm. Let $A>0$ be the fixed quadratic coefficient, $I$ the $3\times3$ identity and $\operatorname{adj}B$ the transposed cofactor matrix. Define $d=4A\operatorname{tr}B+24\det B$, $C=4AI+24\operatorname{adj}B$, and $U_3=2A[(\operatorname{tr}B)^2-\operatorname{tr}(B^2)]$. For a real $3\times3$ matrix $M$, its singular values are the nonnegative square roots of the eigenvalues of $M^{\mathsf T}M$. Its rank is the number of positive singular values. Rank two means one zero singular value, and rank one means two. A singular value that tends to zero as the matrix approaches a rank-deficient point is called soft. A value that stays bounded away from zero in the region considered is called hard. The $t,u,v$ Gaussian integrals give a scalar factor $q_\epsilon(d)=\sqrt{\pi/\epsilon}\exp[-\alpha^2d^2/(4\epsilon)]$ of mass $2\pi/\alpha$ in $d$, a matrix factor $(2\pi)^3/\sqrt{\det(4\epsilon^2I+\alpha^2 C^{\mathsf T}C)}$, and the smooth factor $\exp(i\alpha U_3-\epsilon\|B\|^2)$ (DS-G99v).

<!-- CLAIMS: C-002 -->
Near $B=\sqrt{A/6}\operatorname{diag}(1,6/5,-1)$, two singular values $\sigma_1,\sigma_2$ of $C$ are positive, and $s=\det C/(\sigma_1\sigma_2)$ is a signed coordinate whose absolute value is the third singular value. The scalar constraint $d$ and $s$ are transverse there. Use $(d,s,y)$ as local coordinates with $y\in\mathbb R^7$. For a smooth compactly supported test $\psi$, let $A_\epsilon(d,s,y)$ collect $\psi$, the coordinate Jacobian, the smooth factor above, and the two hard square-root denominators. Set $a(s,y)=A_0(0,s,y)$. Replacing $A_\epsilon$ by $A_0$ costs $O(\epsilon\log(1/\epsilon))$ on a fixed small chart. Replacing $d$ by zero and integrating the Gaussian costs $O(\sqrt{\epsilon}\log(1/\epsilon))$, since the scalar Gaussian has first absolute moment $O(\sqrt\epsilon)$ and the soft integral is $O(\log(1/\epsilon))$ (DS-G99v, DS-G99w).

<!-- CLAIMS: C-003 -->
For fixed $\alpha$, subtract $2(2\pi)^4\log(1/\epsilon)\int a(0,y)dy/\alpha^2$. With an arbitrary matching radius $R>0$ inside the coordinate interval, the remaining functional is (DS-G99w)
$$
\frac{(2\pi)^4}{\alpha^2}\int dy\left[
\int_{\mathbb R}\frac{a(s,y)-a(0,y)\mathbf{1}_{|s|<R}}{|s|}\,ds
+2a(0,y)\ln(\alpha R)\right].
$$

<!-- CLAIMS: C-004 -->
The constant piece integrated over $|s|<R$ gives
$$
\frac{2}{\alpha}\operatorname{arsinh}\!\left(\frac{\alpha R}{2\epsilon}\right).
$$
Dominated convergence gives the limit on the difference. The $R$ derivative of the difference term cancels that of the explicit logarithm. The result still depends on the subtraction scale. For dimensionless regulator units, replacing $\log(1/\epsilon)$ by $\log(\epsilon_0/\epsilon)$ shifts the finite functional by $-2(2\pi)^4\ln(\epsilon_0)\int a(0,y)dy/\alpha^2$. Reference units have to be specified if the damping parameter carries dimensions (DS-G99w).

## Two soft singular values

<!-- CLAIMS: C-005 -->
Set $B=\sqrt{A/6}X$, so $C=4A(I+\operatorname{adj}X)$ and $d=4A\sqrt{A/6}\,g(X)$ for $g(X)=\operatorname{tr}X+\det X$. At $X=\operatorname{diag}(1,1,-1)$ the matrix $C$ has one hard singular value. With $X=\begin{pmatrix}P&u'\\v'^{\mathsf T}&z\end{pmatrix}$, the scalar equation is $g=\operatorname{tr}P+(1+\det P)z-v'^{\mathsf T}\operatorname{adj}P\,u'$. Since $1+\det P=2$ at the witness point, solve locally for $z$ at fixed $d$. When $u'=v'=0$, the soft block in units of $4A$ is $I_2+z\operatorname{adj}P$. The derivative of $z$ with respect to $P$ vanishes at the witness. The soft block derivative is therefore $-\operatorname{adj}_2(\delta P)$, whose determinant as a four-dimensional linear map is $-1$ (DS-G99v, DS-G99x).

<!-- CLAIMS: C-006 -->
Smooth orthogonal left and right frames can isolate the single hard singular direction. The two-dimensional soft block $H$ of $C$ in these frames has the same linearization times $4A$, because derivatives of the frame matrices only multiply the hard block at the witness and have zero soft-to-soft part. The inverse function theorem then supplies local coordinates $(d,H,u',v')$ with $H$ an arbitrary real $2\times2$ matrix. After the hard factor and the scalar Gaussian mass are absorbed in smooth weights, the singular part at fixed $\alpha$ is $(\det(\delta^2 I_2+H^{\mathsf T}H))^{-1/2}$ with $\delta=2\epsilon/\alpha$, up to an overall $\alpha^{-2}$ from the two soft factors (DS-G99x).

<!-- CLAIMS: C-007 -->
Write $H=r\Omega$ with Frobenius radius $r$ and $\Omega$ on the unit sphere in four real matrix entries. The relative regulator is $\eta=\delta/r$. The volume times the kernel is $r\,dr\,d\Omega/\sqrt{(\det\Omega)^2+\eta^2(1+\eta^2)}$. The coordinate $b=\det\Omega$ is regular at $b=0$ on this sphere, since the determinant gradient there has unit norm and zero radial component. With a smooth compact test, a partition near $b=0$ gives the angular logarithm $c(r)\log(r/\delta)$ plus a finite remainder and an error bounded by $O((\delta/r)^{1/2})$ for $r\ge\delta$. To see the error bound, subtract the angular test value at zero, use the Lipschitz bound on the difference, and split the $b$ integral at $|b|=\sqrt{\eta}$. Here $c(r)$ is twice the $b=0$ coarea density, integrated over the remaining angular coordinates with the test weight. The angular remainder bound is uniform in $r$ on the compact chart. The scalar Gaussian replacement remains valid since the integrated kernel is $O(\log(1/\delta))$ (DS-G99x).

<!-- CLAIMS: C-008 -->
The radial measure makes $r\log r$ integrable at zero. The region $r<\delta$ contributes $O(\delta^2)$ to the original integral by the bound $\delta^{-2}$ on the soft kernel. The angular logarithmic coefficient is integrable through $H=0$, where $C$ has rank one. Subtracting its integral times $\log(1/\delta)$ gives a finite local distribution with no separate point-supported divergent term at $H=0$. The finite scale convention for $\log(1/\delta)$ corresponds to $\log(1/\epsilon)+\ln(\alpha/2)$ in the original damping (DS-G99x).

## Numerical checks and scope

<!-- CLAIMS: C-009 -->
For a Gaussian scalar test $e^{-\beta s^2}$ with $\alpha=0.7$ and $\beta=1.3$, subtracting $(2/\alpha)\log(1/\epsilon)$ gives the exact limit $(2\ln\alpha-\ln\beta-\gamma_{\rm E})/\alpha\simeq-2.218471167495$, where $\gamma_{\rm E}$ is the Euler constant. Rust checks three matching radii and Wolfram evaluates the Gaussian integral and the radius derivative independently (DS-G99w).

<!-- CLAIMS: C-010 -->
For the matrix Gaussian test $e^{-\beta r^2}$ with $\beta=1.3$, an orthogonal change of the four entries gives $\det\Omega=(|p|^2-|q|^2)/2$, where $p,q$ are two real pairs on the sphere. Thus $|p|^2$ is uniform on $[0,1]$ and the angular integral is $4\pi^2\operatorname{arsinh}(1/(2\eta\sqrt{1+\eta^2}))$. The radial Gaussian integral minus $(2\pi^2/\beta)\log(1/\delta)$ tends to $-\pi^2(\gamma_{\rm E}+\ln\beta)/\beta\simeq-6.374093666128$. Rust gives $-6.374093479744$ at $\delta=3\times10^{-5}$. Independent Wolfram quadrature gives $-6.374093479690$ there (DS-G99x).

<!-- CLAIMS: C-011 -->
The results remove Abel damping in the stated local charts at fixed $\alpha$ after a specified subtraction (DS-G99w, DS-G99x).

<!-- CLAIMS: C-012 -->
A gauge-compatible prescription for the entire measure, including consistency of local choices and the lattice spacing limit with dynamical gauge fields, is NOT COMPUTED.
