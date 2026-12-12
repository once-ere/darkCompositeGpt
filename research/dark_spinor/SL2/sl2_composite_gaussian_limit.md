# A local composite-field obstruction for the flat Gaussian reference

## Fields and cutoff

<!-- CLAIMS: C-001 -->
Work in flat Euclidean $\mathbb R^4$ with $N$ fixed fermion components. Let $a_L(x)$ be the centered real amplitude fluctuation in the matched Gaussian reference, with Fourier covariance $C_L(p)=N^{-1}\mathbf 1_{\{|p|\le L\}}D_\sigma(|p|^2)$. Here $p$ is Euclidean momentum and $L$ is its radial cutoff. The stipulated covariance is $D_\sigma(s)=\int_{4m^2}^\infty(s+\nu)^{-1}d\mu_\sigma(\nu)$ for a finite positive measure $\mu_\sigma$ and reference mass $m>0$. Let $S_\sigma=\mu_\sigma([4m^2,\infty))>0$. Then $sD_\sigma(s)\to S_\sigma$ and $D_\sigma(s)\le S_\sigma/(s+4m^2)$. These hypotheses apply to the positive amplitude spectrum of the matched quadratic model (DS-B99q, DS-B98d, DS-B98l).

<!-- CLAIMS: C-002 -->
Choose a nonzero real smooth compactly supported function $f$ on $\mathbb R^4$. Its Fourier transform is $\widehat f(q)=\int e^{-iq\cdot x}f(x)\,d^4x$. Define the smeared Wick square, which subtracts the Gaussian mean from the square at each point, by
$$
Z_L(f)=\int f(x)[a_L(x)^2-\mathbb E(a_L(x)^2)]\,d^4x .
$$

<!-- CLAIMS: C-003 -->
At finite cutoff this is well-defined in Gaussian mean square. The local composite $\chi=\sigma^2+\pi^2-m^2$ used in the invariant interaction includes this amplitude square, since $\sigma=m+a_L$ in the Gaussian reference (DS-B98j, DS-B98k, DS-B98l).

## The logarithmic variance

<!-- CLAIMS: C-004 -->
For a centered joint Gaussian, the covariance of two centered squares is twice the square of their two-point covariance. By Fourier transformation and Parseval's identity,
$$
\begin{aligned}
\operatorname{Var} Z_L(f)
  &=\frac{2}{N^2}\int \frac{d^4q}{(2\pi)^4}|\widehat f(q)|^2 I_L(q),\\
I_L(q)&=\int_{\{|p|\le L,\ |q-p|\le L\}}\frac{d^4p}{(2\pi)^4}
 D_\sigma(|p|^2)D_\sigma(|q-p|^2).
\end{aligned}
$$

<!-- CLAIMS: C-005 -->
At each fixed $q$, the product at large $|p|$ is asymptotic to $S_\sigma^2/|p|^4$ uniformly in its direction. Cutting the second momentum changes the outer ball only in a shell of thickness at most $|q|$. This shell contributes $O(|q|/L)$ for fixed $q$. Four-dimensional angular integration then gives $I_L(q)/\log(L/m)\to S_\sigma^2/(8\pi^2)$. For the integral over all $q$, Cauchy–Schwarz applied to the two translated cutoff covariance factors gives $I_L(q)\le I_L(0)$. The bound on $D_\sigma$ shows that $I_L(0)/\log(L/m)$ stays bounded for large $L$. Dominated convergence therefore yields
$$
\lim_{L\to\infty}\frac{\operatorname{Var} Z_L(f)}{\log(L/m)}
   =\frac{S_\sigma^2}{4\pi^2N^2}\|f\|_{L^2(\mathbb R^4)}^2 .
$$

<!-- CLAIMS: C-006 -->
This statement concerns a fixed test function. It shows a divergence after smearing and mean subtraction, which is stronger than divergence of a pointwise expectation (DS-B98l).

## Failure of tightness after any deterministic centering

<!-- CLAIMS: C-007 -->
A family of real random variables is tight if for each $\epsilon>0$ some finite interval contains them all with probability at least $1-\epsilon$. Write $a_L=C_L^{1/2}W$ for a real white noise $W$, using $C_L$ as a Fourier multiplier. Then $Z_L$ is a centered quadratic form in $W$. At each cutoff, diagonalize the real symmetric covariance-weighted multiplication operator $C_L^{1/2}M_f C_L^{1/2}$ where $M_f$ multiplies by $f$. The operator is Hilbert–Schmidt because the finite-cutoff variance integral is finite. The centered quadratic random variable has a mean-square convergent representation $\sum_i\lambda_i(g_i^2-1)$ in its eigenvalues $\lambda_i$, with independent standard real Gaussians $g_i$. For a finite partial sum of that form, the variance is $2\sum_i\lambda_i^2$ and its fourth moment is $3(\operatorname{Var} Z)^2+48\sum_i\lambda_i^4\le15(\operatorname{Var} Z)^2$. The same inequality extends to the limit because the tail converges in fourth moment by the same bound. Both replays verify the exact one-coordinate moments that give this inequality (DS-B98l).

<!-- CLAIMS: C-008 -->
Apply the Paley–Zygmund inequality to $Z_L(f)^2$. The fourth-moment bound gives $\mathbb P(|Z_L(f)|\ge\sqrt{\operatorname{Var}Z_L(f)/2})\ge1/60$. Since the variance grows without bound, the family is not tight. If $Z_L(f)$ could be made tight by subtracting a cutoff-dependent deterministic constant, then the difference of two independent copies would be tight, since the constants cancel. That difference is again a centered Gaussian quadratic form and has twice the variance, so it satisfies the same lower probability bound and cannot be tight. Thus no deterministic centering of this local amplitude square makes it converge in law under the flat reference Gaussian at fixed $N$ (DS-B98l).

## Reference numbers and scope

<!-- CLAIMS: C-009 -->
For the numerical example take $m=0.5$ and $N=3$. The amplitude density in $d\ell$ with $\ell=\log(\nu/(4m^2))$ is $I/[\pi(R^2+I^2)]$. Put $\beta=\sqrt{1-e^{-\ell}}$, $I=\beta^3/(8\pi)$ and $R=.02-.05 e^{-\ell}-\beta^2[-2+\beta(\ell+2\log(1+\beta))]/(8\pi^2)$. The total spectral weight is approximately $69.39929248$ and the variance coefficient per unit squared test-function norm is approximately $13.55525961$. As a separate zero-transfer benchmark, the spectral density of the centered-square variance, $2 I_L(0)/N^2$, grows from approximately $4.34792218$ at $L=8$ to $63.34068$ at $L=4096$. The large-cutoff coefficient follows from the spectral asymptotic rather than a fit to those finite values (DS-B99q, DS-B98l).

<!-- CLAIMS: C-010 -->
The obstruction applies to the direct use of the local amplitude square as a random field under the specified Gaussian law. That law fixes the leading two-point functions. A nonlinear interacting measure can change the ultraviolet field law or require a different prescription for products. The result leaves open construction of such a measure and of its cutoff-free gap, screening and vertex system with fluctuating coframes and links (DS-B98d, DS-B98k, DS-B98l).
