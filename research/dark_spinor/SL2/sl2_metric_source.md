# Local source subtraction for a quadratic coframe observable

## Finite-cutoff formula

<!-- CLAIMS: C-001 -->
A conformal amplitude multiplies all directions of a coframe by the same scalar. Its square contributes to the metric made from that coframe. Use the four-dimensional unit Euclidean torus and a centered real Gaussian amplitude $\phi_N$ with Fourier covariance $c_N(k)=\mathbf 1_{|k|\le N}/(4\pi^2|k|^2+\mu^2)$, where $k\in\mathbb Z^4$ is the integer Fourier wavevector and $\mu>0$ is fixed. A smooth real source $f$ is a test function weighting the centered quadratic observable $Q_N(f)=\int f(x)[\phi_N(x)^2-\mathbb E\phi_N(x)^2]\,d^4x$. Its characteristic functional $Z_N[f]=\mathbb E e^{iQ_N(f)}$ describes the probability law at finite cutoff. This model fixes a Gaussian Euclidean reference for one coframe amplitude (DS-G97z, DS-G98b).

<!-- CLAIMS: C-002 -->
In a real orthonormal Fourier basis put $B_N=C_N^{1/2}M_f C_N^{1/2}$, where $C_N$ is the covariance operator, its square root uses the positive square roots of the eigenvalues, and $M_f$ multiplies by $f$. The observable is a centered quadratic form in independent standard Gaussian variables. For the real eigenvalues $\lambda_j(B_N)$ of this matrix, direct Gaussian integration gives

<!-- CLAIMS: C-003 -->
$$
 \log Z_N[f]=\sum_j[-i\lambda_j(B_N)-\tfrac12\log(1-2i\lambda_j(B_N))].
$$

<!-- CLAIMS: C-004 -->
Use the logarithm continuous from source zero. The quadratic term is $-\operatorname{tr}B_N^2$, where the trace is the sum of diagonal entries. It diverges logarithmically with the Fourier cutoff (DS-G97z, DS-G98b).

## The finite functional after local subtraction

<!-- CLAIMS: C-005 -->
Let $C$ be the uncut covariance and $B=C^{1/2}M_f C^{1/2}$. The cutoff matrices are compressions of $B$ to the retained Fourier modes. They converge in operator norm, since the omitted part of $C^{1/2}$ tends to zero in that norm. For real $f$, comparison of quadratic forms gives $-\|f\|_\infty C\le B\le\|f\|_\infty C$. The same comparison holds for the compressions. The maximum and minimum characterization of eigenvalues therefore bounds the ordered positive and negative eigenvalues of $B_N$ in absolute value by $\|f\|_\infty$ times the ordered eigenvalues of $C$. The cubes of these bounds are summable since $c(k)^3=O(|k|^{-6})$ in four dimensions. Hence after removing the linear and quadratic pieces the sum

<!-- CLAIMS: C-006 -->
$$
 \mathcal R_N[f]=\sum_j[-i\lambda_j(B_N)-\tfrac12\log(1-2i\lambda_j(B_N))+\lambda_j(B_N)^2]
$$

<!-- CLAIMS: C-007 -->
converges to $\mathcal R[f]$. Each ordered eigenvalue converges, and the summand remainder is bounded by a constant times the cube of the absolute eigenvalue. This gives convergence for every fixed real smooth source, including sources outside the small-source Taylor radius (DS-G98b).

<!-- CLAIMS: C-008 -->
The quadratic term uses the coefficient $\Pi_N(p)=2\sum_k c_N(k)c_N(k+p)$ with integer momentum $p$. Its finite relative limit is $\Pi_{\rm rel}(p)=-\sum_k[c(k+p)-c(k)]^2$. The constant $b_\mu=\lim_N[\sum_k c_N(k)^2-\log N/(8\pi^2)]$ exists. The radial integral has this logarithm plus a finite constant, and the sum–integral error converges because the gradient of the squared covariance is integrable at large radius. The cutoff sphere contributes a boundary error of order $N^{-1}$. For the relative term, telescoping a translation by $p$ into unit shifts bounds the norm of the coefficient difference by $|p|_1$ times the largest one-step norm. Here $|p|_1$ is the sum of absolute coordinate values. The one-step norms are uniformly bounded because the uncut squared differences are summable and the cutoff shell has bounded contribution. Thus the relative Fourier coefficient has a uniform polynomial bound and can be summed against the rapidly decaying squared Fourier coefficients of a smooth source (DS-G97z, DS-G98b).

<!-- CLAIMS: C-009 -->
Subtracting only the local logarithmic divergence gives

<!-- CLAIMS: C-010 -->
$$
 \begin{aligned}
 \mathcal Z_{\rm ren}[f]&=\lim_{N\to\infty}
    \exp\!\left[\frac{\log N}{8\pi^2}\int f^2\,d^4x\right] Z_N[f],\\
 \log\mathcal Z_{\rm ren}[f]&=\mathcal R[f]-b_\mu\int f^2\,d^4x
              -\tfrac12\sum_p |\widehat f(p)|^2\Pi_{\rm rel}(p).
 \end{aligned}
$$

<!-- CLAIMS: C-011 -->
The hat denotes the Fourier coefficient. The divergence is local in the source because $f^2$ is evaluated at one point before integration. A finite change in the local convention adds a constant times $\int f^2$ to the logarithm. Terms of order three and higher are unchanged. For example, the limit of the third cumulants at finite cutoff is $8\operatorname{tr} B^3$. A third cumulant here is the third derivative of the log moment-generating function at zero. It is nonzero for a positive constant source profile (DS-G97z, DS-G98b).

## Scope of the result

<!-- CLAIMS: C-012 -->
This prescription cannot be the characteristic functional of a finite complex measure on real metrics. For large $|p|$ and $|k|\le |p|/4$, the ratio $c(k+p)/c(k)$ is uniformly bounded by a constant smaller than one. Hence $-\Pi_{\rm rel}(p)$ dominates a fixed positive multiple of $\sum_{|k|\le |p|/4}c(k)^2$, which diverges logarithmically as $|p|$ increases. Any finite local change in the coefficient of $\int f^2$ adds a momentum-independent constant. Choose a real cosine source at a momentum for which the quadratic contribution to $\log\mathcal Z_{\rm ren}$ is positive. The real part of each summand of $\mathcal R[f]$ is $\lambda^2-\tfrac14\log(1+4\lambda^2)\ge0$. On real multiples $t f$ the modulus of the functional then grows at least as $\exp(c t^2)$ for some $c>0$. The Fourier transform of a finite complex measure on real fields is bounded by the total variation of that measure because the phase insertion has absolute value one. Therefore the stated local subtraction gives a source functional but fails that finite-measure requirement (DS-G97z, DS-G98b).

<!-- CLAIMS: C-013 -->
At mass $\mu=2\pi$ and constant source $f=12$, Rust gives a locally subtracted logarithm of approximately $0.92750-0.18713i$ at $N=192$. Removing the full quadratic term as a comparison gives a real part about $0.03204769$. Wolfram independently enumerates the modes and agrees at common cutoffs. The test supplies a finite source functional for the Gaussian amplitude. The interacting propagating Lorentzian coframe measure remains open (DS-G98b).

<!-- CLAIMS: C-014 -->
![Convergence of the constant-source logarithm and the finite contact coefficient.](sl2_metric_source_figure.pdf)
