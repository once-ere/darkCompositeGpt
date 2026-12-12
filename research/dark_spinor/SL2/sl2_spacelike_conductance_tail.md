# Tail of the spacelike slice conductance and its mesh fluctuations

## Two independent factors in the coefficient

<!-- CLAIMS: C-001 -->
Use the scaled four-by-three Gaussian spatial-column matrix $V=QR$ with positive spatial orientation and conditioned spacelike Lorentz pullback $G=V^\mathsf T\operatorname{diag}(-1,1,1,1)V>0$. Here $Q$ has orthonormal columns, $R$ is upper triangular with positive diagonal, and they are independent before and after conditioning on the frame. Let $q=|Q^\mathsf T e_0|^2$ for the Euclidean unit time vector $e_0$, and $\lambda=1-2q\in(0,1)$ on the conditioned event. The unconditioned $q$ has density $(2/\pi)\sqrt{q/(1-q)}$. Its spacelike probability is $p_*=\tfrac12-1/\pi$. Hence the conditional $\lambda$ density is
$$
f_\lambda(\lambda)=\frac1{\pi p_*}\sqrt{\frac{1-\lambda}{1+\lambda}},
\qquad 0<\lambda<1 .
$$

<!-- CLAIMS: C-002 -->
Let $u$ be the square of the third coordinate of the unit vector $Q^\mathsf T e_0/|Q^\mathsf T e_0|$. This direction is uniform on the two-sphere independently of $\lambda$ and of $R$, by proper right rotations. The absolute coordinate is uniform on $[0,1]$, so $\mathbb E u^2=1/5$ (DS-B97a, DS-B97f).

<!-- CLAIMS: C-003 -->
For the coordinate-three coefficient of the intrinsic spatial Dirichlet form, set $\alpha=(\sqrt{\det G}\,G^{-1})_{33}$. Since $R^{-\mathsf T}e_3=e_3/R_{33}$, it factorizes as
$$
\alpha=X\,Y,\qquad
X=\frac{A}{Z},\quad A=R_{11}R_{22},\quad Z=R_{33},\qquad
Y=\sqrt\lambda(1-u)+\frac{u}{\sqrt\lambda}.
$$

<!-- CLAIMS: C-004 -->
The variables $R_{11},R_{22},Z$ are independent chi variables of dimensions $4,3,2$. This follows by Gaussian Gram–Schmidt. They are independent of the angular pair $(\lambda,u)$, so $X$ and $Y$ are independent. This coefficient is defined in the scaled coframe reference. The corresponding raw coefficient has the extra factor $\delta_h^{-1/2}$ for damping $\delta_h$ (DS-B97a, DS-B97f).

## Tail constant and truncated variance

<!-- CLAIMS: C-005 -->
Averaging the conditional survival over $A$ gives $\mathbb P(X>x)=\mathbb E[1-e^{-A^2/(2x^2)}]$, because $Z$ is chi with two degrees of freedom. Its coefficient in $x^{-2}$ is $\mathbb E A^2/2=6$, by dominated convergence. For large $y$, $Y$ lies between $u/\sqrt\lambda$ and $u/\sqrt\lambda+1$. Since $f_\lambda$ is continuous at zero, the coefficient of its tail in $y^{-2}$ is $f_\lambda(0)\mathbb E u^2=1/(5\pi p_*)$. The two factors have the same tail index (DS-B97f).

<!-- CLAIMS: C-006 -->
To take the product tail, fix a large threshold $L$ and split at $Y=x/L$. On $Y\le x/L$ the survival of $X$ is uniformly approximated by $6Y^2/x^2$ to a relative error tending to zero as $L$ grows. From the $Y$ tail, $\mathbb E[Y^2;Y\le x/L]\sim[2/(5\pi p_*)]\log x$. The complementary event contributes only $O_L(x^{-2})$. Taking $x\to\infty$ first and then $L\to\infty$ gives
$$
\mathbb P(\alpha>x)\sim C\,\frac{\log x}{x^2},
\qquad C=\frac{12}{5\pi p_*}.
$$

<!-- CLAIMS: C-007 -->
Thus the truncated second moment behaves as $C(\log x)^2$. Centering by the finite mean does not change this leading order. Both the nearly lightlike angular factor and the small last Gram–Schmidt length enter the extra logarithm (DS-B97a, DS-B97f).

## Gaussian fluctuation scale on a refining product lattice

<!-- CLAIMS: C-008 -->
For the unit torus with spacing $h=1/n$, let $M=n^4$ and take independent one-site coefficients $\alpha_x$ from the conditioned positive coframe law. Write $a_M=\sqrt M\log M$. A fixed smooth test $f$ has the fluctuation sum $a_M^{-1}\sum_x f(x)(\alpha_x-\mathbb E\alpha_x)$. Truncation at $a_M$ changes the sum with probability at most $M\,\mathbb P(|\alpha-\mathbb E\alpha|>a_M)=O(1/\log M)$. The truncation-induced centering error is also $O(1/\log M)$ after normalization, by integration of the tail. The normalized second moment of the truncated summands tends to $(C/4)\int f^2$, since $\log a_M\sim\tfrac12\log M$ and the squared weights have a Riemann-sum limit (DS-B97f).

<!-- CLAIMS: C-009 -->
The truncated array satisfies the Lindeberg condition. Its contributions above any fixed fraction of $a_M$ are bounded by the difference of two truncated second moments at constant multiples of $a_M$, which is $o((\log a_M)^2)$. Thus for finitely many tests the limiting field is a centered Gaussian family with covariance $(C/4)\int f g$. The proof uses independent positive-reference sites. It does not replace the random elliptic operator by its expected coefficient, and it does not include a phase or matter tilt (DS-B97f).

## Numerical checks

<!-- CLAIMS: C-010 -->
The coefficient $C$ is approximately $4.204652145322$ and the Gaussian fluctuation variance per unit squared test norm is approximately $1.051163036330$. The computed survival at $x=100$ is approximately $0.001801541270377$ and at $x=1000$ is approximately $0.0000276979015591$. Both programs integrate the two angular and Euclidean factors. The scale and the limiting constant follow from the tail proof, rather than fitting these finite thresholds (DS-B97f).
