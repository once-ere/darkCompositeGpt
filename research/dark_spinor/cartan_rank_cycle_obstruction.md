# Rank obstruction to the real Cartan Abel marginal

<!-- CLAIMS: C-001 -->
At fixed invertible coframe and fixed isotropic curvature offset, let $F$ be the real $4\times4$ matrix of the extra Lorentz-vector form in that coframe. Its action is $\alpha U_A(F)$ with $\alpha>0$, $A>0$ and $U_A(F)=2A[(\operatorname{tr}F)^2-\operatorname{tr}(F^2)]+24\det F$. Test the full real $F$ cycle with the positive common damping $e^{-\epsilon\|F\|^2}$, $\epsilon>0$, where $\|\cdot\|$ is the entrywise Euclidean norm in the chosen chart. Use the Lorentzian weight $e^{i\alpha U_A}$ (DS-G99v).

<!-- CLAIMS: C-002 -->
Write $F=\begin{pmatrix}B&u\\v^\mathsf T&t\end{pmatrix}$, with $B$ real $3\times3$, $u,v$ real three-vectors, and $t$ real. Let $I_3$ denote the identity matrix and $\operatorname{adj}B$ the transposed cofactor matrix. Put
$$
\begin{aligned}
U_3(B)&=2A[(\operatorname{tr}B)^2-\operatorname{tr}(B^2)],\\
d(B)&=4A\operatorname{tr}B+24\det B,\\
C(B)&=4A I_3+24\operatorname{adj}B .
\end{aligned}
$$
For a real $3\times3$ matrix $M$, its singular values are the nonnegative square roots of the eigenvalues of $M^{\mathsf T}M$. Its rank is the number of positive singular values. Rank two means one zero singular value, and rank one means two. A singular value that tends to zero as the matrix approaches a rank-deficient point is called soft. A value that stays bounded away from zero in the region considered is called hard. The action polynomial becomes $U_3(B)+t d(B)-v^\mathsf T C(B)u$. Integrating $t,u,v$ exactly at positive damping gives a remaining $B$ density
$$
e^{i\alpha U_3(B)-\epsilon\|B\|^2}
\sqrt{\frac{\pi}{\epsilon}}e^{-\alpha^2d(B)^2/(4\epsilon)}
\frac{(2\pi)^3}{\sqrt{\det(4\epsilon^2 I_3+\alpha^2 C(B)^\mathsf T C(B))}} .
$$
The absolute factor is positive. Its last denominator follows by pairing the singular directions of the real matrix $C(B)$ (DS-G99v).

<!-- CLAIMS: C-003 -->
For $B=\sqrt{A/6}X$, write $g(X)=\operatorname{tr}X+\det X$ and $h(X)=\det(I_3+\operatorname{adj}X)$. Then $d=4A\sqrt{A/6}\,g$ and $\det C=(4A)^3 h$. At the diagonal witness $X=\operatorname{diag}(1,6/5,-1)$, $g=h=0$ and $I_3+\operatorname{adj}X$ has rank two. Keeping the middle entry $y=6/5$ fixed and varying the first and third diagonal entries $x,z$, the Jacobian of $(g,h)$ with respect to $(x,z)$ is $2(1-y^2)=-22/25$. Thus $g,h$ are independent local transverse coordinates in the full nine-dimensional $B$ space near the witness (DS-G99v).

<!-- CLAIMS: C-004 -->
The two nonzero singular values of $C$ stay bounded above and away from zero in a sufficiently small neighborhood. Its third singular value is comparable to $|h|$ there because the product of all three singular values is $|\det C|$. In the local coordinates $(g,h)$ the positive amplitude therefore contains a Gaussian of width $\sqrt\epsilon$ in $g$ with finite limiting mass, and a soft factor comparable to $(\epsilon^2+h^2)^{-1/2}$. Integrating the latter over a fixed interval produces a logarithm. More explicitly, for a local soft variable $s$ and fixed $R>0$,
$$
\int_{-R}^{R}\frac{ds}{\sqrt{4\epsilon^2+\alpha^2 s^2}}
=\frac{2}{\alpha}\operatorname{arsinh}\frac{\alpha R}{2\epsilon}
=\frac{2}{\alpha}\log(1/\epsilon)+O(1).
$$
Here the constant $2/\alpha$ belongs to the normalized one-variable integral. The other cell factors are bounded geometric weights (DS-G99v).

<!-- CLAIMS: C-005 -->
To test the marginal as a distribution, multiply it by a nonnegative compactly supported function of $B$ which is positive at the witness. Take the support small enough that, after a constant phase rotation, the real part of $e^{i\alpha U_3(B)}$ is uniformly positive on it. The test integral then diverges at least logarithmically as $\epsilon\to0$. Thus this common-damping real cycle does not give a finite local $B$ marginal, even at fixed spacing and fixed coframe. A modified contour, a subtraction prescription compatible with the interacting constraints, and a physical quantum continuum remain **NOT COMPUTED** (DS-G99v).
