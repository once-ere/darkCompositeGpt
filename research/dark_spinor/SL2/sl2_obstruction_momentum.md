# SL2 obstruction recalculation I. Momentum-space sharp cutoff

## Starting spectral input

<!-- CLAIMS: C-001 -->
Use the flat Gaussian amplitude covariance fixed by the positive SL2 spectral prescription. For $s\ge0$ put $D(s)=\int d\mu(\nu)/(s+\nu)$, where $\mu$ is a finite positive measure on $[4m^2,\infty)$, $m>0$, and $S=\int d\mu>0$. For $N$ fixed fermion components, the centered real field $a_L$ has Fourier covariance $\mathbf1_{\{|p|\le L\}}D(|p|^2)/N$ in four Euclidean dimensions. The mass gap bounds $D(0)$, and dominated convergence gives $sD(s)\to S$ with $sD(s)\le S$. These are input properties of the covariance. The behavior of its square is calculated below (DS-B99q, DS-B98p).

<!-- CLAIMS: C-002 -->
Let $f$ be a nonzero real Schwartz function and use $\widehat f(q)=\int e^{-iq\cdot x}f(x)\,d^4x$. Define the smeared square with its mean subtracted by $Z_L(f)=\int f(x)[a_L(x)^2-\mathbb E a_L(x)^2]\,d^4x$. The elementary Gaussian fourth-moment identity gives the following expression, with both sharp field cutoffs included:
$$
\operatorname{Var} Z_L(f)=\frac{2}{N^2}\int\frac{d^4q}{(2\pi)^4}|\widehat f(q)|^2\,I_L(q),
\qquad
I_L(q)=\int_{\substack{|p|\le L\\|q-p|\le L}}\frac{d^4p}{(2\pi)^4}
 D(|p|^2)D(|q-p|^2).
$$

## Asymptotic coefficient at any fixed transfer

<!-- CLAIMS: C-003 -->
For fixed $q$ and $|p|\to\infty$, the ratio $|q-p|/|p|$ tends uniformly to one over directions of $p$. The product inside $I_L(q)$ is therefore $[S^2+o(1)]/|p|^4$. At fixed $q$, the removed part of the ball due to the second constraint lies within $L-|q|<|p|\le L$, giving a contribution $O(|q|/L)$ when $L$ is large. The area of the unit sphere in four dimensions is $2\pi^2$. Integrating in radius gives $I_L(q)/\log(L/m)\to S^2/(8\pi^2)$. The $o(1)$ factor integrates to $o(\log L)$ by splitting the integral at a fixed large radius and then bounding its exterior uniformly (DS-B98p).

<!-- CLAIMS: C-004 -->
For integration over $q$, write $I_L(q)$ as the pairing of two translated copies of the same cutoff covariance in momentum space. Cauchy–Schwarz gives $I_L(q)\le I_L(0)$ uniformly in $q$. The ratio $I_L(0)/\log(L/m)$ stays bounded for all sufficiently large $L$. The square-integrability of $\widehat f$ and dominated convergence now give
$$
\lim_{L\to\infty}\frac{\operatorname{Var}Z_L(f)}{\log(L/m)}
=\frac{S^2}{4\pi^2N^2}\int_{\mathbb R^4}|f(x)|^2\,d^4x.
$$

<!-- CLAIMS: C-005 -->
The coefficient is strictly positive for every nonzero $f$ at fixed $N$ (DS-B98p).

## From divergent variance to failure of deterministic centering

<!-- CLAIMS: C-006 -->
At a fixed cutoff the centered square is a quadratic Gaussian random variable. Write $a_L=C_L^{1/2}W$ with real white noise $W$ and covariance operator $C_L$. Diagonalize $C_L^{1/2}M_f C_L^{1/2}$ on real $L^2$, where $M_f$ multiplies by $f$. Its squared eigenvalues sum to a finite number by the variance integral. It is a mean-square sum of independent terms $\lambda_j(g_j^2-1)$ with unit normal $g_j$. A single $g_j^2-1$ has variance $2$ and fourth moment $60$. Independence gives a fourth moment for the sum at most $15$ times its variance squared, first for finite sums and then for the mean-square limit by the same fourth-moment bound on tails. Applying this bound to the nonnegative squared variable gives
$$
\mathbb P\!\left(|Z_L(f)|\ge \sqrt{\operatorname{Var}Z_L(f)/2}\right)\ge\frac1{60}.
$$

<!-- CLAIMS: C-007 -->
For example, the inequality follows by bounding the mean on the complementary event by half the variance and using Cauchy–Schwarz on the tail. This proves the unscaled centered family is not tight. A deterministic subtraction cannot fix it. If shifted variables were tight, differences of independent copies would be tight. Such differences are again centered Gaussian quadratic variables, with twice the variance and the same fourth-moment bound. Tightness is necessary for convergence in law. This obstruction concerns the composite in the prescribed Gaussian law, and does not infer failure of every interacting construction (DS-B98p).

## Numerical check with nonzero transfers

<!-- CLAIMS: C-008 -->
For the project reference use $m=0.5$, $N=3$ and $\ell=\log[\nu/(4m^2)]$. The amplitude spectral density in $d\ell$ is $I/[\pi(R^2+I^2)]$ with $\beta=\sqrt{1-e^{-\ell}}$, $I=\beta^3/(8\pi)$, and $R=.02-.05e^{-\ell}-\beta^2[-2+\beta(\ell+2\log(1+\beta))]/(8\pi^2)$. At $L=8$, the variance densities $2I_L(q)/N^2$ are approximately $4.347922$, $4.131692$, and $2.811929$ at $|q|=0,1,4$. For $f(x)=\pi^{-1}e^{-|x|^2/2}$, which has unit squared $L^2$ norm, its variance at $L=8$ is about $4.010422$. The limiting coefficient per unit squared test norm is about $13.55525961$. The calculation uses the intersection of both momentum balls for each transfer (DS-B99q, DS-B98p).
