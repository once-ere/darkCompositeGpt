# SL2 obstruction recalculation III. Positive two-particle spectrum

## A subtracted pair of propagators

<!-- CLAIMS: C-001 -->
Let the flat amplitude covariance be $D(s)/N$ at squared Euclidean momentum $s$, with $N$ fixed and $D(s)=\int_{\nu_0}^\infty(s+\nu)^{-1}d\mu(\nu)$, $\nu_0=4m^2>0$. Here $\mu$ is the prescribed positive amplitude measure and $S=\int d\mu$ is finite and positive. To study the square, first take two fixed squared masses $a,b\ge\nu_0$ and the product of their propagators in the Gaussian contraction. For a Euclidean probe of squared magnitude $s$, denote the loop by $B_{a,b}(s)$ and first calculate its finite difference from zero transfer (DS-B99q, DS-B98r).

<!-- CLAIMS: C-002 -->
The identity $1/(A B)=\int_0^1[xA+(1-x)B]^{-2}dx$ combines the propagators. After shifting the loop momentum the denominators are squared with mass parameters $d=x a+(1-x)b+x(1-x)s$ and $d_0=x a+(1-x)b$. The difference is integrable. Four-dimensional radial integration of $[(p^2+d)^{-2}-(p^2+d_0)^{-2}]$ with measure $d^4p/(2\pi)^4$ gives $-\log(d/d_0)/(16\pi^2)$. One can carry out the shift with a common radial cutoff and then take its limit. The displaced boundary error is $O(|Q|/L)$ for fixed probe momentum $Q$ of square $s$, since the individual integrands are $O(L^{-4})$ there. Thus
$$
B_{a,b}(s)-B_{a,b}(0)=-\frac1{16\pi^2}\int_0^1
  \log\!\left(1+\frac{s\,x(1-x)}{x a+(1-x)b}\right)\,dx .
$$

<!-- CLAIMS: C-003 -->
This uses a direct Euclidean difference at fixed transfer, without a subtraction of the spectral measure (DS-B98r).

## Deriving the positive two-particle density

<!-- CLAIMS: C-004 -->
Write $\theta(x)=[x a+(1-x)b]/[x(1-x)]$ for $0<x<1$. The logarithm is $\int_{\theta(x)}^\infty s/[z(z+s)]\,dz$, where $z$ denotes a squared two-particle mass. The condition $\theta(x)\le z$ holds on a parameter interval of length
$$
b_{a,b}(z)=\frac{\sqrt{(z-(\sqrt a+\sqrt b)^2)(z-(\sqrt a-\sqrt b)^2)}}{z}
\quad\text{for } z>(\sqrt a+\sqrt b)^2 ,
$$
and the interval is empty below threshold. In fact one solves the quadratic inequality $zx^2+(a-b-z)x+b\le0$. The minimum threshold follows from $\theta(x)=a/(1-x)+b/x\ge(\sqrt a+\sqrt b)^2$. For $x_*=\sqrt b/(\sqrt a+\sqrt b)$, the quadratic is negative above threshold. It is positive at both endpoints, so both roots lie in $(0,1)$. Thus $b_{a,b}(z)$ is also the positive two-particle phase-space factor in this normalization (DS-B98r).

<!-- CLAIMS: C-005 -->
The two elementary pairings of the Gaussian square give $2/N^2$ times the bubble. Exchanging the positive parameter and spectral integrals in its subtracted form gives
$$
\rho_\square(z)=\frac{1}{8\pi^2N^2}\int\!\!\int b_{a,b}(z)\,d\mu(a)d\mu(b),
\qquad
\Pi(s)-\Pi(0)=-\int_{4\nu_0}^\infty\rho_\square(z)\frac{s}{z(z+s)}\,dz .
$$

<!-- CLAIMS: C-006 -->
Here $\Pi(s)$ denotes the formal squared-field covariance density, and the displayed difference is a finite Euclidean integral. One has $0\le b_{a,b}(z)\le1$ and $b_{a,b}(z)\to1$ for every fixed pair of masses. Thus the positive density tends to $\rho_\infty=S^2/(8\pi^2 N^2)>0$ by dominated convergence (DS-B98r).

## Consequence for the covariance

<!-- CLAIMS: C-007 -->
Cutting the positive two-particle spectrum at squared mass $Z$ in the unsubtracted covariance gives $\int_{4\nu_0}^Z\rho_\square(z)/(s+z)\,dz$. For each fixed $s$ this grows as $\rho_\infty\log(Z/\nu_0)+o(\log Z)$. Since $Z$ is a squared mass, the coefficient per logarithm of mass is $2\rho_\infty$. The divergence is independent of fixed transfer to leading order. In position language it has the form of a contact term, a distribution supported where the two points coincide (DS-B98r).

<!-- CLAIMS: C-008 -->
The finite subtracted expression is negative for $s>0$ and behaves as $-\rho_\infty\log(s/\nu_0)+o(\log s)$ at high $s$. To obtain this limit, replace the density by its asymptotic constant outside a fixed mass interval and integrate $s/[z(z+s)]$. A finite constant added to this subtraction cannot make it a nonnegative covariance density at every momentum. A test whose Fourier support lies in a region of negative density would have negative variance. The positive measure exists, and its unsubtracted covariance integral diverges. This identifies the covariance obstruction for the Gaussian square and explains why this particular finite difference plus a constant does not define a positive law. It does not assume a collision of terms in the previous momentum or position calculations (DS-B98r).

## Numerical reference

<!-- CLAIMS: C-009 -->
Use $m=0.5$ and $N=3$. Define $\ell=\log(\nu/(4m^2))$, $\beta=\sqrt{1-e^{-\ell}}$, $I=\beta^3/(8\pi)$, and $R=.02-.05e^{-\ell}-\beta^2[-2+\beta(\ell+2\log(1+\beta))]/(8\pi^2)$. The density in $d\ell$ is $I/[\pi(R^2+I^2)]$. This gives $\rho_\infty\approx6.777629806$. At $z=16,100$ the computed densities are approximately $0.47504319,1.99778318$. With physical masses $1,2$ (squared masses $a=1,b=4$) and $s=3$, the subtracted Feynman and dispersion integrals after omitting the common prefactor both give approximately $-0.192991503711$ (DS-B99q, DS-B98r).
