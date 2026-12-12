# Vector fluctuations in the uniform gap equation

## Which variation is computed

<!-- CLAIMS: C-001 -->
Use the four-dimensional Euclidean flat reference at real scalar amplitude $r=m>0$ and zero phase and vector backgrounds. The amplitude $r$ is the constant scalar insertion in the Dirac inverse. Let $s=|K|^2$ for Euclidean momentum $K$ and let $k_T(r;s)$ be the transverse eigenvalue of the leading vector Hessian per fermion component. The Hessian is the second variation of the action in the fields. Its prescribed value at $r=m$ is $1/D_T(s)$. The bare vector Hessian is held fixed under variation of $r$. Let $N$ denote the fermion component count. The first Gaussian fluctuation correction to the effective potential per unit volume is of order one, while the leading potential is of order $N$. The derivative of its vector contribution with respect to $r$, evaluated at $m$, is the contribution to the constant gap equation studied here (DS-B98d, DS-B98e, DS-B98h).

<!-- CLAIMS: C-002 -->
Take an outer vector momentum cutoff $L$, a Pauli–Villars mass scale $\Lambda>0$, and positive leading vector covariance $D_T(s)=\int_0^\infty (s+\nu)^{-1}d\mu_T(\nu)$ held fixed. Here $\nu$ is squared spectral mass and $\mu_T$ is a finite positive measure. The massless atom contributes a simple pole. If $S_T=\int d\mu_T$ denotes its total weight, then $sD_T(s)\to S_T$ as $s\to\infty$ and $sD_T(s)\le S_T$ for $s>0$ by dominated convergence. These conditions specify which leading covariance is used at all outer momenta when $\Lambda$ varies (DS-B99q, DS-B98h).

## Exact determinant derivative

<!-- CLAIMS: C-003 -->
Let $t=x(1-x)$ for $0\le x\le1$, let $M_j^2=m^2+j\Lambda^2$, and use $(c_0,c_1,c_2)=(1,-2,1)$. By inserting a constant scalar in the regulated vector two-point function, its three equal transverse entries have the derivative
$$
B_\Lambda(k)=\left.\partial_r k_T(r;k^2)\right|_{m}
=-\frac{m}{\pi^2}\int_0^1 t k^2\sum_{j=0}^2\frac{c_j}{M_j^2+t k^2}\,dx.
$$

<!-- CLAIMS: C-004 -->
The bare vector matching operator depends on the reference $m$ assigned once, and its derivative with respect to the field value $r$ is zero. Differentiating the Gaussian trace logarithm and taking the angular integral in four dimensions gives the vector force per volume:
$$
G_T(L,\Lambda)=\frac{3}{16\pi^2}\int_0^L k^3 D_T(k^2)B_\Lambda(k)\,dk.
$$

<!-- CLAIMS: C-005 -->
The factor three refers to the dimension of the subspace perpendicular to a nonzero Euclidean vector momentum. The coefficient sum in $B_\Lambda$ is $2\Lambda^4/[a(a+\Lambda^2)(a+2\Lambda^2)]$ with $a=m^2+t k^2$. Thus the force is strictly negative for positive cutoffs (DS-B98e, DS-B98h).

## Separate and joint cutoff limits

<!-- CLAIMS: C-006 -->
For fixed $\Lambda$ use $v=t k^2$. There are two equal halves of the parameter interval. In the resulting integral the measure is $2k^{-2}(1-4v/k^2)^{-1/2}dv$ on $[0,k^2/4]$. The function $v\sum_j c_j/(M_j^2+v)$ is integrable on $[0,\infty)$ and is $O(v^{-2})$ at large $v$. On $0\le v\le k^2/8$ the Jacobian factor is bounded and tends to one. On the rest of the interval the $O(v^{-2})$ bound and the integrated square-root factor give an $O(k^{-2})$ error in the scaled integral. Therefore
$$
\begin{aligned}
J_\Lambda&=\int_0^\infty v\sum_j\frac{c_j}{M_j^2+v}\,dv
 =\sum_j c_j M_j^2\log M_j^2>0,\\
\lim_{k\to\infty} k^2 B_\Lambda(k)&=-\frac{2m}{\pi^2}J_\Lambda,\qquad
\lim_{L\to\infty}\frac{G_T(L,\Lambda)}{\log L}
=-\frac{3mS_T}{8\pi^4}J_\Lambda .
\end{aligned}
$$

<!-- CLAIMS: C-007 -->
The mass unit in the logarithm drops out by $\sum_j c_jM_j^2=0$. The last limit follows by integrating the asymptotic $1/k$ integrand. In contrast, if $\Lambda\to\infty$ at fixed $k$ first, then $B_\infty(k)\to-m/\pi^2$ as $k\to\infty$, and the vector force grows as $-3mS_T L^2/(32\pi^4)$ to leading order (DS-B98h).

<!-- CLAIMS: C-008 -->
Along $\Lambda/L\to\eta>0$, set $k=Lu$ in the radial integral. For fixed $u>0$ and $0<x<1$, the soft scalar triangle has a limit with the regulator masses retained in the rescaled denominators. The bounded integrand satisfies $0\le t k^2\sum c_j/(M_j^2+t k^2)\le1$, and $k^2 D_T(k^2)\le S_T$. These estimates justify integration of the pointwise rescaled limit:
$$
\lim_{L\to\infty}\frac{G_T(L,\Lambda)}{L^2}
=-\frac{3mS_T}{16\pi^4}
\int_0^1 dx\int_0^1\frac{2\eta^4 u\,du}
 {(\eta^2+x(1-x)u^2)(2\eta^2+x(1-x)u^2)} .
$$

<!-- CLAIMS: C-009 -->
The double integral is strictly positive and tends to $1/2$ as $\eta\to\infty$. Thus fixed-momentum removal of the fermion cutoff alone supplies no finite limit to this vector part of the gap equation. A finite-regulator constant gap condition can absorb the vector force with the invariant potential term $\tfrac12 a_T(\sigma^2+\pi^2-m^2)$, where $\sigma=r,\pi=0$ on the reference ray. Choose $a_T=-G_T(L,\Lambda)/m>0$. This coefficient is of order one in $N$ at fixed cutoffs and grows when the cutoffs are removed. The original leading potential is of order $N$. This fixes the vector contribution to retuning at the same prescribed $m$. The total condition also includes the amplitude and phase Gaussian derivatives and requires a consistent choice of counterterms for the coupled two- and three-point functions (DS-B98d, DS-B98f, DS-B98h).

## Numerical reference

<!-- CLAIMS: C-010 -->
Use $m=0.5$ and vector slope $0.01$. For $\ell=\log(\nu/(4m^2))\ge0$, put $\beta=\sqrt{1-e^{-\ell}}$, $v=\beta-\beta^3/3$, $R=0.01-[-16/9+2\beta^2/3+v(\ell+2\log(1+\beta))]/(8\pi^2)$ and $I=v/(8\pi)$. The continuous spectral density in $d\ell$ is $I/[\pi(R^2+I^2)]$ and the massless atom has weight $100$. The resulting $S_T$ is approximately $172.89109318$. At fixed $\Lambda=2$, the coefficient of $\log L$ is approximately $-1.585384705$. Along $\Lambda/L=1/2,1,2$, the $L^2$ coefficients are approximately $-0.057111447$, $-0.074180640$, and $-0.080695292$. With the fermion cutoff removed first the $L^2$ coefficient is $-0.083198292$. Both programs compute the spectral weight and the cutoff coefficients (DS-B99q, DS-B98h).
