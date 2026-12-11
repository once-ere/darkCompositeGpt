# Local finite parts of the Gaussian-regularized Cartan marginal

## Regulated marginal

<!-- CLAIMS: C-001 -->
Fix a coframe $(e^a)_{a=0}^3$, a basis of real one-forms, and write the auxiliary one-forms as $f^a=\sum_{b=0}^3F^a{}_b e^b$. Let $F=\begin{pmatrix}B&u\\v^{\mathsf T}&t\end{pmatrix}$ with $B\in\mathbb R^{3\times3}$, $u,v\in\mathbb R^3$, and $t\in\mathbb R$. Fix the action factor $\alpha>0$ and the quadratic coefficient $A>0$. Use Gaussian damping $\exp(-\epsilon\|F\|_{\mathrm F}^2)$, with $\epsilon>0$ and Frobenius norm $\|\cdot\|_{\mathrm F}$. This norm is the square root of the sum of squares of the entries. All variables are dimensionless, and $\log$ denotes the natural logarithm. For an integer $j\ge1$, let $I_j$ denote the $j\times j$ identity matrix. Let $\operatorname{adj}B$ be the transpose of the cofactor matrix. Put $d=4A\operatorname{tr}B+24\det B$, $C=4A I_3+24\operatorname{adj}B$, and $U_3=2A[(\operatorname{tr}B)^2-\operatorname{tr}(B^2)]$. Let $M\in\mathbb R^{3\times3}$, and let $M^{\mathsf T}$ denote its transpose. Define the singular values of $M$ to be the nonnegative square roots of the eigenvalues of $M^{\mathsf T}M$, counted with multiplicity. Define the kernel by $\ker M=\{x\in\mathbb R^3:Mx=0\}$ and the rank by $\operatorname{rank}M=\dim\{Mx:x\in\mathbb R^3\}$. Since $x^{\mathsf T}M^{\mathsf T}Mx=\|Mx\|_2^2$, where $\|\cdot\|_2$ is the Euclidean norm, $\ker(M^{\mathsf T}M)=\ker M$. Therefore exactly $\dim\ker M$ singular values are zero and exactly $\operatorname{rank}M$ are positive. Integration over $t,u,v$ produces the scalar factor $q_\epsilon(d)=\sqrt{\pi/\epsilon}\exp[-\alpha^2d^2/(4\epsilon)]$ of mass $2\pi/\alpha$, the matrix factor $(2\pi)^3/\sqrt{\det(4\epsilon^2 I_3+\alpha^2 C^{\mathsf T}C)}$, and the smooth factor $\exp(i\alpha U_3-\epsilon\|B\|_{\mathrm F}^2)$ (DS-G99v).

<!-- CLAIMS: C-002 -->
Near $B=\sqrt{A/6}\operatorname{diag}(1,6/5,-1)$, two singular values $\sigma_1,\sigma_2$ of $C$ are positive, and $s=\det C/(\sigma_1\sigma_2)$ is a signed coordinate whose absolute value is the third singular value. The differentials of $d$ and $s$ are linearly independent there. Use $(d,s,y)$ as local coordinates with $y\in\mathbb R^7$. For a smooth compactly supported test $\psi$, let $A_\epsilon(d,s,y)$ collect $\psi$, the coordinate Jacobian, the smooth factor above, and the two denominator factors corresponding to singular values bounded away from zero. Set $a(s,y)=A_0(0,s,y)$. Replacing $A_\epsilon$ by $A_0$ costs $O(\epsilon\log(1/\epsilon))$ on a fixed small chart. Replacing $d$ by zero and integrating the Gaussian costs $O(\sqrt{\epsilon}\log(1/\epsilon))$, since the scalar Gaussian has first absolute moment $O(\sqrt\epsilon)$ and the integral over $s$ is $O(\log(1/\epsilon))$ (DS-G99v, DS-G99w).

<!-- CLAIMS: C-003 -->
At fixed $\alpha$ the logarithmic term is $2(2\pi)^4\log(1/\epsilon)\int_{\mathbb R^7}a(0,y)\,dy/\alpha^2$. Let $R>0$ be within the coordinate interval and let $\mathbf 1_{\{|s|<R\}}$ equal one for $|s|<R$ and zero otherwise. After subtracting the logarithmic term, the limiting functional is (DS-G99w)
$$
\frac{(2\pi)^4}{\alpha^2}\int_{\mathbb R^7}dy\left[
\int_{\mathbb R}\frac{a(s,y)-a(0,y)\mathbf 1_{\{|s|<R\}}}{|s|}\,ds
+2a(0,y)\log(\alpha R)\right].
$$

<!-- CLAIMS: C-004 -->
The constant piece integrated over $|s|<R$ gives
$$
\frac{2}{\alpha}\operatorname{arsinh}\!\left(\frac{\alpha R}{2\epsilon}\right).
$$
Dominated convergence gives the limit on the difference. The $R$ derivative of the difference term cancels that of the explicit logarithm. The result still depends on the subtraction scale. For dimensionless regulator units, replacing $\log(1/\epsilon)$ by $\log(\epsilon_0/\epsilon)$ shifts the finite functional by $-2(2\pi)^4\ln(\epsilon_0)\int a(0,y)dy/\alpha^2$. Reference units have to be specified if the damping parameter carries dimensions (DS-G99w).

## Neighborhood of a matrix with two zero singular values

<!-- CLAIMS: C-005 -->
Put $B=\sqrt{A/6}\,X$ with $X\in\mathbb R^{3\times3}$, so $C=4A(I_3+\operatorname{adj}X)$ and $d=4A\sqrt{A/6}\,g(X)$ for $g(X)=\operatorname{tr}X+\det X$. For $X=\operatorname{diag}(1,1,-1)$, the matrix $C$ has rank one. Write $X=\begin{pmatrix}P&u'\\(v')^{\mathsf T}&z\end{pmatrix}$, with $P\in\mathbb R^{2\times2}$, $u',v'\in\mathbb R^2$, and $z\in\mathbb R$. The constraint is $g=\operatorname{tr}P+(1+\det P)z-(v')^{\mathsf T}\operatorname{adj}P\,u'$. Since $1+\det P=2$ at the diagonal example, the implicit function theorem gives $z$ as a function of the other entries and $d$. When $u'=v'=0$, the upper-left block of $C/(4A)$ is $I_2+z\operatorname{adj}P$. At fixed $d$ the first variation of $z$ with respect to $P$ vanishes at $X=\operatorname{diag}(1,1,-1)$. The differential of this block in a matrix increment $Y\in\mathbb R^{2\times2}$ is $-\operatorname{adj}Y$, with determinant $-1$ as a linear map on the four entries (DS-G99v, DS-G99x).

<!-- CLAIMS: C-006 -->
Choose smooth orthonormal bases in the left and right singular subspaces to separate the isolated positive singular value of $C$. Let $H$ be the $2\times2$ block for the other two singular values. The differential of $H$ in the four entries of $P$ at the diagonal example is $4A$ times the differential just computed. The derivatives of the two orthonormal bases do not contribute to this block because $C$ has only one nonzero diagonal entry there in these bases. The inverse function theorem supplies local coordinates $(d,H,u',v')$. After extracting the factor for the isolated positive singular value and the mass of the scalar Gaussian, the remaining factor is $\alpha^{-2}\det(\delta^2 I_2+H^{\mathsf T}H)^{-1/2}$ with $\delta=2\epsilon/\alpha$ (DS-G99x).

<!-- CLAIMS: C-007 -->
For $H\ne0$ write $H=r\Omega$, where $r=\|H\|_{\mathrm F}$ and $\Omega=H/r$ lies on the unit sphere in $\mathbb R^{2\times2}$. Let $d\Omega$ denote surface measure and let $\eta=\delta/r$. In these coordinates the product of Lebesgue measure and the matrix factor, apart from the constant $\alpha^{-2}$, is $r\,dr\,d\Omega/\sqrt{(\det\Omega)^2+\eta^2(1+\eta^2)}$. The coordinate $b=\det\Omega$ is regular at $b=0$ on this sphere, since the determinant gradient there has unit norm and zero radial component. With a smooth compact test, a partition near $b=0$ gives the angular logarithm $c(r)\log(r/\delta)$ plus a finite remainder and an error bounded by $O((\delta/r)^{1/2})$ for $r\ge\delta$. To see the error bound, subtract the angular test value at zero, use the Lipschitz bound on the difference, and split the $b$ integral at $|b|=\sqrt{\eta}$. Here $c(r)$ is twice the density at $b=0$ obtained by integrating the angular test function over the remaining coordinates, including the coordinate Jacobian. The angular remainder bound is uniform in $r$ on the compact chart. The scalar Gaussian replacement remains valid since the integrated kernel is $O(\log(1/\delta))$ (DS-G99x).

<!-- CLAIMS: C-008 -->
The radial measure makes $r\log r$ integrable at zero. The region $r<\delta$ contributes $O(\delta^2)$ to the original integral by the bound $\delta^{-2}$ on the factor $\det(\delta^2 I_2+H^{\mathsf T}H)^{-1/2}$. The angular logarithmic coefficient is integrable through $H=0$, where $C$ has rank one. Subtracting its integral times $\log(1/\delta)$ gives a finite local distribution with no separate divergent term supported on the subset $d=0$, $H=0$. The choice of logarithmic subtraction $\log(1/\delta)$ corresponds to $\log(1/\epsilon)+\ln(\alpha/2)$ in the original damping (DS-G99x).

## Numerical checks and scope

<!-- CLAIMS: C-009 -->
For a Gaussian scalar test $e^{-\beta s^2}$ with $\alpha=0.7$ and $\beta=1.3$, subtracting $(2/\alpha)\log(1/\epsilon)$ gives the exact limit $(2\ln\alpha-\ln\beta-\gamma_{\rm E})/\alpha\simeq-2.218471167495$, where $\gamma_{\rm E}$ is the Euler–Mascheroni constant. Rust checks three matching radii and Wolfram evaluates the Gaussian integral and the radius derivative independently (DS-G99w).

<!-- CLAIMS: C-010 -->
For the matrix Gaussian test $e^{-\beta r^2}$ with $\beta=1.3$, an orthogonal change of the four entries gives $\det\Omega=(|p|^2-|q|^2)/2$, where $p,q$ are two real pairs on the sphere. Thus $|p|^2$ is uniform on $[0,1]$ and the angular integral is $4\pi^2\operatorname{arsinh}(1/(2\eta\sqrt{1+\eta^2}))$. The radial Gaussian integral minus $(2\pi^2/\beta)\log(1/\delta)$ tends to $-\pi^2(\gamma_{\rm E}+\ln\beta)/\beta\simeq-6.374093666128$. Rust gives $-6.374093479744$ at $\delta=3\times10^{-5}$. Independent Wolfram quadrature gives $-6.374093479690$ there (DS-G99x).

<!-- CLAIMS: C-011 -->
The results remove the Gaussian damping in the stated local charts at fixed $\alpha$ after a specified subtraction (DS-G99w, DS-G99x).

<!-- CLAIMS: C-012 -->
A prescription for the full gauge measure, including the integral over dynamical gauge fields and the limit as the lattice spacing tends to zero, is NOT COMPUTED.
