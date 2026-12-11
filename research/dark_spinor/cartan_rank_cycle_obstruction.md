# Divergence of the Cartan marginal when its coupling matrix has rank two

<!-- CLAIMS: C-001 -->
At a fixed cell let $(e^a)_{a=0}^3$ be an invertible coframe, a basis of real one-forms. Express the auxiliary one-forms as $f^a=\sum_{b=0}^3 F^a{}_b e^b$, so $F\in\mathbb R^{4\times4}$. Fix the action factor $\alpha>0$ and the coefficient $A>0$ from the isotropic curvature background. Define the real action polynomial $U_A(F)=2A[(\operatorname{tr}F)^2-\operatorname{tr}(F^2)]+24\det F$. The regulated integral over $F$ uses the weight $\exp(i\alpha U_A(F)-\epsilon\|F\|_{\mathrm F}^2)$ with $\epsilon>0$. The Frobenius norm $\|F\|_{\mathrm F}$ is the square root of the sum of the squared entries (DS-G99v).

<!-- CLAIMS: C-002 -->
Write $F=\begin{pmatrix}B&u\\v^\mathsf T&t\end{pmatrix}$, with $B$ real $3\times3$, $u,v$ real three-vectors, and $t$ real. Let $I_3$ denote the identity matrix and $\operatorname{adj}B$ the transposed cofactor matrix. Put
$$
\begin{aligned}
U_3(B)&=2A[(\operatorname{tr}B)^2-\operatorname{tr}(B^2)],\\
d(B)&=4A\operatorname{tr}B+24\det B,\\
C(B)&=4A I_3+24\operatorname{adj}B .
\end{aligned}
$$
Let $M\in\mathbb R^{3\times3}$, and let $M^{\mathsf T}$ denote its transpose. Define the singular values of $M$ to be the nonnegative square roots of the eigenvalues of $M^{\mathsf T}M$, counted with multiplicity. Define the kernel by $\ker M=\{x\in\mathbb R^3:Mx=0\}$ and the rank by $\operatorname{rank}M=\dim\{Mx:x\in\mathbb R^3\}$. Since $x^{\mathsf T}M^{\mathsf T}Mx=\|Mx\|_2^2$, where $\|\cdot\|_2$ is the Euclidean norm, $\ker(M^{\mathsf T}M)=\ker M$. Therefore exactly $\dim\ker M$ singular values are zero and exactly $\operatorname{rank}M$ are positive. The action polynomial becomes $U_3(B)+t d(B)-v^\mathsf T C(B)u$. Integrating $t,u,v$ exactly at positive damping gives a remaining $B$ density
$$
e^{i\alpha U_3(B)-\epsilon\|B\|^2}
\sqrt{\frac{\pi}{\epsilon}}e^{-\alpha^2d(B)^2/(4\epsilon)}
\frac{(2\pi)^3}{\sqrt{\det(4\epsilon^2 I_3+\alpha^2 C(B)^\mathsf T C(B))}} .
$$
The factor multiplying the oscillatory exponential is positive. The denominator follows from the singular value decomposition of $C(B)$ (DS-G99v).

<!-- CLAIMS: C-003 -->
For $B=\sqrt{A/6}X$, write $g(X)=\operatorname{tr}X+\det X$ and $h(X)=\det(I_3+\operatorname{adj}X)$. Then $d=4A\sqrt{A/6}\,g$ and $\det C=(4A)^3 h$. At the diagonal example $X=\operatorname{diag}(1,6/5,-1)$, $g=h=0$ and $I_3+\operatorname{adj}X$ has rank two. Keeping the middle entry $y=6/5$ fixed and varying the first and third diagonal entries $x,z$, the determinant of the Jacobian matrix of $(g,h)$ with respect to $(x,z)$ is $2(1-y^2)=-22/25$. Thus $g,h$ have linearly independent differentials and can be completed to a local coordinate system in the nine-dimensional space of matrices $B$ (DS-G99v).

<!-- CLAIMS: C-004 -->
The two nonzero singular values of $C$ stay bounded above and away from zero in a sufficiently small neighborhood. Its third singular value is comparable to $|h|$ there because the product of all three singular values is $|\det C|$. In the local coordinates $(g,h)$ the positive amplitude therefore contains a Gaussian of width $\sqrt\epsilon$ in $g$ with finite limiting mass, and a factor comparable to $(\epsilon^2+h^2)^{-1/2}$. Integrating the latter over a fixed interval produces a logarithm. More explicitly, for a local coordinate $s$ whose absolute value is the vanishing singular value and fixed $R>0$,
$$
\int_{-R}^{R}\frac{ds}{\sqrt{4\epsilon^2+\alpha^2 s^2}}
=\frac{2}{\alpha}\operatorname{arsinh}\frac{\alpha R}{2\epsilon}
=\frac{2}{\alpha}\log(1/\epsilon)+O(1).
$$
Here the constant $2/\alpha$ belongs to the normalized one-variable integral. The other cell factors are bounded geometric weights (DS-G99v).

<!-- CLAIMS: C-005 -->
Let $\psi$ be a nonnegative smooth function of $B$ with compact support that is positive at $B=\sqrt{A/6}\operatorname{diag}(1,6/5,-1)$. Choose its support small enough that multiplication of the integrand by a fixed complex number of modulus one makes the real part of the phase factor uniformly positive. The real part of the resulting integral then grows at least as fast as a positive constant times $\log(1/\epsilon)$ as $\epsilon\to0^+$, where $\log$ is the natural logarithm. Thus the regulated $B$ marginal has no finite distributional limit on this neighborhood before subtraction, even at fixed lattice spacing and fixed coframe. The result concerns this real integration domain and Gaussian regulator (DS-G99v).
