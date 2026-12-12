# Removing the spatial smoothing from the conformal volume interaction

## The smoothing and its removal

<!-- CLAIMS: C-001 -->
Take a Euclidean time circle of length $L=8$ and a spatial three-torus of side $2\pi$. Denote the space-time volume by $|\mathcal M|=L(2\pi)^3$. A real scalar field $\phi_N$ defines the conformal coframe $e^a=e^{\phi_N}dx^a$, whose volume is $V_N=\int_{\mathcal M}\exp(4\phi_N(x))\,d^4x$. Here $N\ge1$ controls an added spatial derivative term. For spatial Fourier label $\mathbf k\in\mathbb Z^3$, use the periodic oscillator with frequency $\Omega_N(\mathbf k)=\sqrt{1+|\mathbf k|^2+N^{-22}|\mathbf k|^{24}}$. The Gaussian covariance eigenvalue at time Fourier label $n\in\mathbb Z$ is $a_N(n,\mathbf k)=[(2\pi n/L)^2+\Omega_N(\mathbf k)^2]^{-1}$. All coordinates use fixed reference units. At each finite $N$, the high spatial derivative term allows the continuity and reflection-positivity arguments of DS-G98d. As $N\to\infty$ the covariance eigenvalues converge to those of the ordinary second-order unit-mass Euclidean scalar on the same torus (DS-G98d, DS-G98e).

<!-- CLAIMS: C-002 -->
Write $\sigma_N^2=\mathbb E[\phi_N(x)^2]$ for the point variance, independent of $x$. Summing the time frequencies by the oscillator formula gives

<!-- CLAIMS: C-003 -->
$$
 \sigma_N^2=\frac{1}{(2\pi)^3}
       \sum_{\mathbf k\in\mathbb Z^3}
       \frac{1}{2\Omega_N(\mathbf k)\tanh[L\Omega_N(\mathbf k)/2]}.
$$

<!-- CLAIMS: C-004 -->
For $1\le|\mathbf k|\le N$ the frequency is comparable to $|\mathbf k|$, with constants independent of $N$. Above $N$ it is bounded below by $N^{-11}|\mathbf k|^{12}$. The corresponding radial sums imply $\sigma_N^2$ is of order $N^2$. Its leading coefficient follows by rescaling $\mathbf k=N\mathbf y$ in the Riemann sum. Away from $\mathbf y=0$, $\Omega_N(N\mathbf y)/N$ tends to $\sqrt{|\mathbf y|^2+|\mathbf y|^{24}}$ and the hyperbolic tangent tends to one. The small-radius part $|\mathbf k|\le\varepsilon N$ contributes at most a constant times $\varepsilon^2+N^{-2}$ after dividing by $N^2$, and the part $|\mathbf k|>RN$ contributes at most a constant times $R^{-9}$ for $R\ge1$. These bounds justify the Riemann-sum limit (DS-G98e).

<!-- CLAIMS: C-005 -->
$$
 \lim_{N\to\infty}\frac{\sigma_N^2}{N^2}
 =\frac{1}{4\pi^2}\int_0^\infty\frac{r\,dr}{\sqrt{1+r^{22}}}
 =\frac{B(1/11,9/22)}{88\pi^2},
 \qquad B(a,b)=\int_0^\infty \frac{t^{a-1}\,dt}{(1+t)^{a+b}}.
$$

## What happens to the unrenormalized volume

<!-- CLAIMS: C-006 -->
For reference covariance $C_N(x-y)=\mathbb E[\phi_N(x)\phi_N(y)]$, define $\rho_N=C_N/\sigma_N^2$. By the Fourier Parseval identity, its mean square over the torus is $\sum_{n,\mathbf k} a_N^2/(\sum_{n,\mathbf k}a_N)^2$. This tends to zero since $0<a_N\le1$ and $\sum a_N=|\mathcal M|\sigma_N^2$ diverges (DS-G98e).

<!-- CLAIMS: C-007 -->
Fix a real threshold $H$. The mean spatial and temporal fraction of points with $\phi_N>H$ tends to $1/2$, because the variance tends to infinity. The variance of that fraction tends to zero. Indeed, its variance is the integral over pairs of points of the covariance of the two threshold indicators, divided by $|\mathcal M|^2$. After scaling the amplitudes by $\sigma_N$, this covariance is a bounded continuous function of the threshold and the correlation coefficient near $(0,0)$ and is zero there by independence of the two standard Gaussian variables. The correlations converge to zero in measure by the preceding mean-square bound, and the integrand is bounded. Therefore the fraction tends to $1/2$ in probability. On an event whose probability approaches one, the fraction exceeds $1/4$, so $V_N\ge|\mathcal M|e^{4H}/4$. Choosing $H$ arbitrarily large proves $V_N\to+\infty$ in probability. For each fixed $\lambda>0$ this gives $\mathbb E e^{-\lambda V_N}\to0$. It leaves the rare configurations favored by the normalized unrenormalized weight to be analyzed separately (DS-G98e).

## What happens with Gaussian Wick normalization

<!-- CLAIMS: C-008 -->
Wick normalization of this exponential divides by its Gaussian pointwise expectation. In this model it gives the volume $\widehat V_N=e^{-8\sigma_N^2}V_N$, with $\mathbb E\widehat V_N=|\mathcal M|$ at each $N$. To bound typical volumes, let $M_N=\sup_{x\in\mathcal M}|\phi_N(x)|$. The Gaussian incremental variance has the following two estimates. For a small spatial separation $\delta x$, it is bounded by a constant times $N^4|\delta x|^2$, since the Fourier sum of $|\mathbf k|^2/\Omega_N(\mathbf k)$ is of order at most $N^4$. For time separation $0<\delta t\le N^{-1}$, each oscillator contributes at most a constant times $\min(\delta t,\Omega_N(\mathbf k)^{-1})$. Split this sum at radius $R=(N^{11}/\delta t)^{1/12}\ge N$. The interior bound is of order $R^3\delta t$ and the exterior bound is of order $N^{11}R^{-9}$. Together these are of order $N^2(N\delta t)^{3/4}$ (DS-G98d, DS-G98e).

<!-- CLAIMS: C-009 -->
Use a space-time grid of spacing comparable to $N^{-1}$, and then refine it dyadically. It has of order $N^4$ points initially, with standard deviations of order $N$. At refinement level $j$ there are at most a constant times $N^4\,2^{4j}$ increments, each with standard deviation at most a constant times $N\,2^{-3j/8}$ by the spatial and temporal estimates. The expected maximum of $m$ Gaussian magnitudes with standard deviations at most $s$ is bounded by $s\sqrt{2\log(2m)}$, also for correlated variables. Applying this to the grid and the refinements and summing the increments gives $\mathbb E M_N=O(N\sqrt{\log(2+N)})$. Thus $M_N/\sigma_N^2\to0$ in probability. In particular $|\log(V_N/|\mathcal M|)|\le4M_N$, and the Wick volume tends to zero in probability despite its constant expectation (DS-G98e).

<!-- CLAIMS: C-010 -->
For fixed $\lambda>0$, $e^{-\lambda\widehat V_N}$ tends to one in probability, and its boundedness implies convergence in $L^1$ to one. The normalized Wick-tilted law approaches the Gaussian reference law at the same cutoff in total variation, meaning that the supremum of the absolute probability difference over measurable events tends to zero. Since the reference covariance eigenvalues converge, the smeared fields converge to the second-order Gaussian law. Here a smeared field is its integral against a fixed square-integrable test function. One can couple the Fourier coefficients with common unit Gaussian variables and apply dominated convergence to the variance of the difference of each smeared field. The limiting smeared-field law is Gaussian (DS-G98e).

<!-- CLAIMS: C-011 -->
More generally, $\log\widehat V_N/\sigma_N^2\to-8$ in probability. For positive cutoff-dependent strengths $\lambda_N$, if $\limsup \log(\lambda_N)/\sigma_N^2<8$, the Wick weight again tends to one. If $\liminf \log(\lambda_N)/\sigma_N^2>8$, its normalizer tends to zero. These bounds leave the critical rate and any associated interacting limit open. They apply to the specified volume interaction and smoothing trajectory of the conformal sector (DS-G98e).

## Variance replay

<!-- CLAIMS: C-012 -->
The numerical comparison sums the modes $|\mathbf k|\le4N$ and all temporal modes. The omitted scaled variance tends to the corresponding limiting radial tail above $r=4$, bounded by $1/(36\pi^2 4^9)$. This bound follows by replacing the limiting radial integrand for $r\ge4$ by $r^{-10}/(4\pi^2)$. The Rust program counts spatial modes by symmetry of the integer lattice. Wolfram enumerates signed labels and evaluates the beta function independently. The figure shows the growth of point variance relative to $N^2$. The proof uses the full covariance, including the spatial tail (DS-G98e).

<!-- CLAIMS: C-013 -->
![Point variance divided by the square of the smoothing scale, approaching the analytic coefficient (DS-G98e).](sl2_isotropic_volume_figure.pdf)
