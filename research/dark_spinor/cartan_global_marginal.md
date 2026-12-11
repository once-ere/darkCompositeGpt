# Logarithmic subtraction in the Cartan marginal distribution

## Regulated marginal

<!-- CLAIMS: C-001 -->
Let $(e^a)_{a=0}^3$ be a fixed oriented coframe, meaning a basis of one-forms at the cell. Write the auxiliary one-forms as $f^a=\sum_{b=0}^3 F^a{}_b e^b$, with real coefficient matrix $F$. In block form let $F=\begin{pmatrix}B&u\\v^{\mathsf T}&t\end{pmatrix}$, where $B$ is a real $3\times3$ matrix, $u,v\in\mathbb R^3$, and $t\in\mathbb R$. Fix the coefficient $A>0$ of the isotropic background and the action factor $\alpha>0$. The cell action is $\alpha U_A(F)$, where
$$
U_A(F)=2A[(\operatorname{tr}F)^2-\operatorname{tr}(F^2)]+24\det F .
$$
Use the weight $\exp(i\alpha U_A(F)-\epsilon\|F\|_{\mathrm F}^2)$, where $\epsilon>0$ and the Frobenius norm $\|F\|_{\mathrm F}$ is the square root of the sum of squares of its entries. Use dimensionless coordinates and let $\log$ denote the natural logarithm. Let $I_j$ denote the $j\times j$ identity matrix and $\operatorname{adj}B$ the transpose of the cofactor matrix. Define
$$
d(B)=4A\operatorname{tr}B+24\det B,\quad
C(B)=4A I_3+24\operatorname{adj}B,\quad
U_3(B)=2A[(\operatorname{tr}B)^2-\operatorname{tr}(B^2)] .
$$
Let $M\in\mathbb R^{3\times3}$, and let $M^{\mathsf T}$ denote its transpose. Define the singular values of $M$ to be the nonnegative square roots of the eigenvalues of $M^{\mathsf T}M$, counted with multiplicity. Define the kernel by $\ker M=\{x\in\mathbb R^3:Mx=0\}$ and the rank by $\operatorname{rank}M=\dim\{Mx:x\in\mathbb R^3\}$. Since $x^{\mathsf T}M^{\mathsf T}Mx=\|Mx\|_2^2$, where $\|\cdot\|_2$ is the Euclidean norm, $\ker(M^{\mathsf T}M)=\ker M$. Therefore exactly $\dim\ker M$ singular values are zero and exactly $\operatorname{rank}M$ are positive. For example, the singular values of $\operatorname{diag}(2,1,0)$ are $2,1,0$, and the rank is two. Set $\delta=2\epsilon/\alpha$. In the regulated integral each singular value $\sigma$ of $C(B)$ contributes a factor $(\sigma^2+\delta^2)^{-1/2}$. At $\sigma=0$ the factor equals $1/\delta$. Define the normalized Gaussian $\rho_\epsilon(d)=\alpha e^{-\alpha^2d^2/(4\epsilon)}/(2\sqrt{\pi\epsilon})$, with $\int_{\mathbb R}\rho_\epsilon(d)\,dd=1$. Integrate over $t,u,v$ with Lebesgue measure and divide by $(2\pi/\alpha)^4$. The resulting density with respect to Lebesgue measure on $B$ is (DS-G99v)
$$
p_{\alpha,\epsilon}(B)=
\frac{\rho_\epsilon(d(B))\,e^{i\alpha U_3(B)-\epsilon\|B\|_{\mathrm F}^2}}
     {\sqrt{\det(C(B)^{\mathsf T}C(B)+\delta^2 I_3)}} .
$$

## Classification on the hypersurface defined by the scalar constraint

<!-- CLAIMS: C-002 -->
Put $B=\sqrt{A/6}\,X$, with $X\in\mathbb R^{3\times3}$. Define $\tau=\operatorname{tr}X$, $\Delta=\det X$, $s_2=\operatorname{tr}(\operatorname{adj}X)$, $g=\tau+\Delta$, and $J=I_3+\operatorname{adj}X$. Then $d=4A\sqrt{A/6}\,g$ and $C=4AJ$, so $C$ and $J$ have the same rank. The differential of $g$ in a matrix direction $Y$ is $(\mathrm{d}g)_X[Y]=\operatorname{tr}(JY)$. For every $X$, the linear functional $(\mathrm{d}g)_X$ is nonzero. That would require $J=0$, which would give $\det(\operatorname{adj}X)=\det(-I_3)=-1$, in contradiction with $\det(\operatorname{adj}X)=\Delta^2$. In particular the set $g=0$ is a smooth hypersurface. Define $h=\det J=1+s_2+\Delta g$. On $g=h=0$ the characteristic polynomial, with scalar argument $\lambda$, is $\det(\lambda I_3-X)=(\lambda-\tau)(\lambda-1)(\lambda+1)$ (DS-G99y).

<!-- CLAIMS: C-003 -->
At a simultaneous zero of $g$ and $h$, transversality means that $(\mathrm{d}g)_X$ and $(\mathrm{d}h)_X$ are linearly independent linear functionals on matrix increments $Y$. On $g=h=0$, one has $(\mathrm{d}h)_X[Y]-\Delta(\mathrm{d}g)_X[Y]=(\mathrm{d}s_2)_X[Y]=\operatorname{tr}[(\tau I_3-X)Y]$. Linear dependence would imply $\tau I_3-X=cJ$ for some $c\in\mathbb R$. Since $JX=X+\Delta I_3=X-\tau I_3$, this gives $J(X+cI_3)=0$. If $\operatorname{rank}J=2$, it follows that $\operatorname{rank}(X+cI_3)\le1$. For $\tau\ne\pm1$ the three eigenvalues are distinct, so this is impossible. For $\tau=\pm1$ it requires a two-dimensional eigenspace for the repeated eigenvalue. In that case $X$ is diagonalizable over $\mathbb R$ and is similar to $\operatorname{diag}(s,s,-s)$ for $s=\tau\in\{-1,1\}$. Such an $X$ gives $\operatorname{rank}J=1$. Thus $(\mathrm{d}g)_X$ and $(\mathrm{d}h)_X$ are independent at every simultaneous zero with $\operatorname{rank}C=2$ (DS-G99y).

<!-- CLAIMS: C-004 -->
At a point of $g=0$ with $\operatorname{rank}C=1$, the matrix $X$ is invertible. A singular $X$ would have $\operatorname{rank}(\operatorname{adj}X)\le1$ and hence $\operatorname{rank}J\ge2$. Thus $JX=X-\tau I_3$ has rank one. The characteristic polynomial then forces $\tau=s\in\{-1,1\}$, and $X$ is similar to $\operatorname{diag}(s,s,-s)$. Near a diagonal representative, write $X=\begin{pmatrix}P&u'\\ (v')^{\mathsf T}&z\end{pmatrix}$, with $P\in\mathbb R^{2\times2}$, $u',v'\in\mathbb R^2$, and $z\in\mathbb R$. The equation $g=0$ determines $z$ locally because its partial derivative with respect to $z$ is $1+\det P=2$ at the representative. At $u'=v'=0$ and fixed $g$, the first variation of $z$ with respect to $P$ vanishes there. The upper-left block of $J$ is then $I_2+z\operatorname{adj}P$, and its differential in a $2\times2$ increment $Y$ is $-s\,\operatorname{adj}Y$, an invertible linear map. This differential can be viewed as a map into $\operatorname{Hom}(\ker J,\mathbb R^3/\operatorname{im}J)$, the vector space of linear maps from the kernel of $J$ to the quotient by its image. Similarity preserves the surjectivity of this differential. Near each point with $\operatorname{rank}C=1$, the eigenvalue of $C^{\mathsf T}C$ corresponding to the isolated positive singular value is separated from the other two. The same holds for $CC^{\mathsf T}$. Their spectral projections therefore give smooth local orthonormal bases for the decompositions into the isolated directions and their orthogonal complements. The isolated positive singular value can be separated from the remaining $2\times2$ block $H$, whose two singular values vanish at the point. The inverse function theorem supplies local coordinates $(d,H,y)$, where $H$ varies over four real entries and $y\in\mathbb R^4$ (DS-G99x, DS-G99y).

## Subtraction for smooth functions of compact support

<!-- CLAIMS: C-005 -->
Let $\psi\in C_c^\infty(\mathbb R^{3\times3})$, the space of smooth functions of compact support on the real $3\times3$ matrices. Define $T_{\alpha,\epsilon}(\psi)=\int_{\mathbb R^{3\times3}}\psi(B)p_{\alpha,\epsilon}(B)\,dB$. A finite partition of unity covers the part of the support with $d=0$ by neighborhoods centered at matrices for which $\operatorname{rank}C$ is three, two, or one. In the first type all three denominator factors stay bounded away from zero, and averaging the smooth density against $\rho_\epsilon$ has an ordinary limit. Near a point of rank two, denote the two singular values bounded away from zero by $\sigma_1,\sigma_2$ and set $s_0=\det C/(\sigma_1\sigma_2)$. The product $\sigma_1\sigma_2$ is smooth and positive there, and the third singular value is $|s_0|$. Transversality gives local coordinates $(d,s_0,y)$ with $y\in\mathbb R^7$. In the rank-one coordinates from the previous section and these rank-two coordinates, the singular factors can be held fixed while replacing the smooth amplitude by its value at $d=0$. Since the first absolute moment of $\rho_\epsilon$ is $O(\sqrt\epsilon)$, the error is $O(\sqrt\epsilon\log(1/\delta))$ at fixed $\alpha$. On each compact coordinate support, the remaining smooth factors converge together with their first derivatives at rate $O(\epsilon+\delta^2)$. These factors include $e^{-\epsilon\|B\|_{\mathrm F}^2}$ and the denominator factors for singular values bounded away from zero. Replacing them by their limits contributes $O((\epsilon+\delta^2)\log(1/\delta))$. Let $\operatorname{arsinh}$ denote the inverse hyperbolic sine. For a fixed $R>0$ within the coordinate interval,
$$
\int_{-R}^R\frac{ds_0}{\sqrt{s_0^2+\delta^2}}
    =2\operatorname{arsinh}(R/\delta)
    =2\log(1/\delta)+O(1)
$$
as $\delta\to0^+$. Subtracting the value of the smooth amplitude at $s_0=0$ gives an integrable remainder. Thus the logarithmic coefficient in this coordinate is twice that amplitude at zero (DS-G99v, DS-G99w, DS-G99y).

<!-- CLAIMS: C-006 -->
In the coordinates $(d,H,y)$ near a point with $\operatorname{rank}C=1$, write $H=r\Omega$ for $r=\|H\|_{\mathrm F}>0$. The matrix $\Omega=H/r$ belongs to the unit sphere $S^3$ in the space of real $2\times2$ matrices. The factor from the two singular values of $H$ is $\det(H^{\mathsf T}H+\delta^2 I_2)^{-1/2}$. Combining it with the four-dimensional polar-coordinate volume gives the radial measure $r\,dr$ and angular kernel
$$
\frac{1}{\sqrt{b^2+\eta^2}},\qquad
b=\det\Omega,\qquad
\eta=\frac{\delta}{r}\sqrt{1+(\delta/r)^2}.
$$
At $b=0$ the differential of $\det\Omega$ along the sphere is nonzero, so $b$ is a local coordinate. Use a partition of unity on the sphere and integrate over the other angular coordinates. For $r\ge\delta$ the angular integral is $L(r)\log(1/\eta)$ plus a uniformly bounded remainder that converges for each $r>0$. Here $L(r)$ is twice the integral of the resulting smooth angular density at $b=0$, including the partition weights. This follows by subtracting that density at zero and bounding the difference by a constant times $|b|$. Since
$$
\log(1/\eta)-\log(1/\delta)=\log r-\tfrac12\log\!\bigl(1+(\delta/r)^2\bigr),
$$
the remaining logarithms are integrable against $r\,dr$ on a bounded interval, uniformly as $\delta\to0^+$. On $r<\delta$ the original matrix factor is bounded by $\delta^{-2}$ and integrates to $O(\delta^2)$. The omitted logarithmic term from $r<\delta$ is $O(\delta^2\log(1/\delta))$. Thus the single logarithmic subtraction suffices in each rank-one neighborhood. On compact subsets with $d$ bounded away from zero, the scalar Gaussian suppresses every inverse power of $\delta$ (DS-G99v, DS-G99x, DS-G99y).

<!-- CLAIMS: C-007 -->
Choose a positive dimensionless subtraction scale $\ell$. Define the logarithmic coefficient $R_\alpha$ and finite part $S_{\alpha,\ell}$, both acting on $\psi\in C_c^\infty(\mathbb R^{3\times3})$, by
$$
R_\alpha(\psi)=
\lim_{\epsilon\to0^+}\frac{T_{\alpha,\epsilon}(\psi)}{\log(1/\delta)},\qquad
S_{\alpha,\ell}(\psi)=
\lim_{\epsilon\to0^+}
\left[T_{\alpha,\epsilon}(\psi)-R_\alpha(\psi)\log(\ell/\delta)\right].
$$
The local estimates prove existence and continuity on test functions with a fixed compact support. Hence $R_\alpha$ and $S_{\alpha,\ell}$ are distributions, meaning continuous linear functionals on smooth functions of compact support. Their definitions as limits of $T_{\alpha,\epsilon}$ give independence from the chosen partition of unity. For another positive scale $\ell'$,
$$
S_{\alpha,\ell'}(\psi)-S_{\alpha,\ell}(\psi)
=-R_\alpha(\psi)\log(\ell'/\ell).
$$
A positive rescaling of the regulator leaves the coefficient of the logarithmic divergence unchanged in the scalar normal form. In fact, for $c>0$,
$$
\lim_{\delta\to0^+}\left[
\int_{-1}^1\frac{ds_0}{\sqrt{s_0^2+c^2\delta^2}}-2\log(2/\delta)
\right]=-2\log c
$$
(DS-G99v, DS-G99w, DS-G99x, DS-G99y, DS-G99z).

## Scope

<!-- CLAIMS: C-008 -->
This construction fixes the coframe and isotropic-curvature background and integrates the marginal density against a smooth function of compact support. It specifies the subtraction scale and proves consistency over all such matrix charts. A positive Euclidean norm imposed on Lorentz-frame matrix entries changes under a boost. For example conjugating $\operatorname{diag}(1,0)$ by the two-dimensional boost with entries $5/4$ on the diagonal and $3/4$ off diagonal changes its squared Frobenius norm from $1$ to $289/64$ (DS-G99z).

<!-- CLAIMS: C-009 -->
A distribution defined here on smooth functions of compact support does not by itself specify an integral against the constant function one. The gauge measure for fluctuating coframes and links, an extension that permits such noncompact tests, and the interacting continuum limit remain NOT COMPUTED.
