# The quadratic coframe observable at a four-dimensional Fourier cutoff

## A test of a Gaussian geometry prescription

<!-- CLAIMS: C-001 -->
Use the Euclidean unit torus $\mathbb T^4=[0,1]^4$ with opposite faces identified and coordinate volume one. A coframe is an invertible matrix taking coordinate components into frame components. For a conformal fluctuation, each frame direction is multiplied by the same scalar amplitude. Multiplying a flat coframe by $1+\phi$ would give a metric proportional to $(1+\phi)^2$. The linear term in this expression is a smeared free scalar observable. The quadratic term is a local product of two amplitudes, also called a composite observable. Here we test that term with a specified Gaussian reference for $\phi$. This is a test of a free Euclidean propagator prescription for an amplitude, with no assumption of pointwise invertibility, and with no identification with a quantum measure for all Lorentzian coframes (DS-G97z).

<!-- CLAIMS: C-002 -->
Let $\phi_N$ be a centered real Gaussian field with the finite Fourier series on wavevectors $k\in\mathbb Z^4$, $|k|\le N$, where $|\cdot|$ denotes Euclidean length. The covariance operator is diagonal in the Fourier basis $e^{2\pi i k\cdot x}$, with eigenvalues

<!-- CLAIMS: C-003 -->
$$
 c_N(k)=\frac{\mathbf 1_{|k|\le N}}{4\pi^2|k|^2+\mu^2}.
$$

<!-- CLAIMS: C-004 -->
The positive parameter $\mu$ is held fixed. Its role is to give the constant Fourier mode a finite variance. Center the square by subtracting its pointwise mean, defining $Q_N(f)=\int_{\mathbb T^4} f(x)(\phi_N(x)^2-\mathbb E\phi_N(x)^2)\,d^4x$ for a smooth real test function $f$. This subtraction is Wick ordering for a Gaussian square. The integral against the test function is called smearing (DS-G97z).

## Logarithmic divergence and its limiting fluctuation

<!-- CLAIMS: C-005 -->
The Gaussian fourth moment gives

<!-- CLAIMS: C-006 -->
$$
 \operatorname{Cov}(Q_N(f),Q_N(g))
 =\sum_{p\in\mathbb Z^4}\overline{\widehat f(p)}\,\widehat g(p)\,\Pi_N(p),
 \qquad \Pi_N(p)=2\sum_{k\in\mathbb Z^4}c_N(k)c_N(k+p).
$$

<!-- CLAIMS: C-007 -->
The hat denotes the Fourier coefficient in the stated basis and the overbar denotes complex conjugation. At fixed $p$, the difference $\Pi_N(p)-\Pi_N(0)$ has a finite limit. Away from the cutoff boundary the summand difference is $O(|k|^{-5})$ at large $|k|$, hence summable in four dimensions. The shell of modes displaced across the cutoff has $O_p(N^3)$ terms of size $O(N^{-4})$. At zero momentum,

<!-- CLAIMS: C-008 -->
$$
 \Pi_N(0)=\frac{1}{4\pi^2}\log N+O(1).
$$

<!-- CLAIMS: C-009 -->
Indeed the volume integral of the leading term $2/(16\pi^4 |k|^4)$ has this coefficient, since the unit sphere in four dimensions has area $2\pi^2$. Approximating the sum by this integral changes it by a bounded amount: the derivatives of the summand are $O(|k|^{-5})$, which bounds the total discrepancy of the unit lattice cells at large radius. Cauchy–Schwarz gives $\Pi_N(p)\le\Pi_N(0)$ for all $p$, so the summation against the test functions can be interchanged with the scaled limit. The scaled covariance tends to $(4\pi^2)^{-1}\int f(x)g(x)\,d^4x$ (DS-G97z).

<!-- CLAIMS: C-010 -->
In fact the variables $Q_N(f)/\sqrt{\log N}$ converge jointly for every finite family of test functions to centered Gaussian white noise, meaning a Gaussian distribution whose covariance is the stated integral of the two test functions. To see this, use a real orthonormal Fourier basis and write $Q_N(f)=z^{\mathsf T}B_Nz-\operatorname{tr}B_N$, with $z$ a vector of independent standard Gaussians and $B_N=C_N^{1/2}M_f C_N^{1/2}$. Here $C_N$ is the Fourier covariance operator, $M_f$ multiplies by $f$, and $\operatorname{tr}$ denotes the sum of diagonal entries. The eigenvalues of $B_N$ are uniformly bounded by $\|f\|_\infty/\mu^2$, and the sum of their squares is $O(\log N)$ by the variance formula. Diagonalization expresses the centered quadratic form as a sum of independently scaled centered squares of Gaussians. For order $r\ge2$, its cumulant, the order-$r$ coefficient in the logarithm of the moment-generating function multiplied by $r!$, is $2^{r-1}(r-1)!\operatorname{tr}B_N^r$. Bounding the higher power trace by the maximum absolute eigenvalue to power $r-2$ times the sum of squares proves that all scaled cumulants above order two tend to zero. The moments therefore converge to those of a Gaussian, which is uniquely determined by its moments. Applying this argument to every linear combination of the tests gives the claimed joint limit (DS-G97z).

<!-- CLAIMS: C-011 -->
For a nonzero $f$ the scaled limit has a continuous nondegenerate law. Consequently the unscaled centered square is not tight as a real random variable: the probability that it lies in any fixed-length interval tends to zero even if the interval center is chosen separately at each cutoff. This follows from convergence to a continuous distribution, which gives uniform convergence of the distribution functions of the scaled variables. Adding a deterministic subtraction beyond Wick centering therefore cannot give a cutoff-free random metric square on this prescription. The linear term in $(1+\phi_N)^2$ has bounded smeared variance, so it also disappears after division by $\sqrt{\log N}$ (DS-G97z).

## A finite relative two-point coefficient

<!-- CLAIMS: C-012 -->
At fixed Fourier momentum $p$, a local contact subtraction can instead define the following relative coefficient. At finite cutoff $\Pi_N(p)-\Pi_N(0)=-\sum_k[c_N(k+p)-c_N(k)]^2$ exactly, since the sum of $c_N^2$ is unchanged by an integer shift (DS-G97z).

<!-- CLAIMS: C-013 -->
$$
 \Pi_{\rm rel}(p)=\lim_{N\to\infty}[\Pi_N(p)-\Pi_N(0)]
   =-\sum_{k\in\mathbb Z^4}\bigl[c(k+p)-c(k)\bigr]^2 ,
 \qquad c(k)=(4\pi^2|k|^2+\mu^2)^{-1}.
$$

<!-- CLAIMS: C-014 -->
The cutoff boundary terms in the squared difference vanish as the cutoff is removed. The remaining sum converges absolutely, as a single difference of uncut coefficients decays as the inverse cube of the wavevector length. A constant Fourier coefficient corresponds to a contact term, a contribution localized at coincident points. This subtraction fixes the relative two-point coefficient by setting its zero-momentum value to zero. The result is nonpositive and strictly negative at nonzero $p$. That relative coefficient by itself cannot serve as the covariance of a real random metric, since a covariance has nonnegative Fourier eigenvalues in a translation-invariant Gaussian law (DS-G97z).

<!-- CLAIMS: C-015 -->
For $\mu=2\pi$, the Rust check counts integer Fourier modes in spherical cutoffs and the Wolfram check enumerates the modes independently. The zero-momentum variance increases with the predicted logarithmic slope $1/(4\pi^2)\simeq0.0253303$. Truncating the uncut squared-difference sum to $|k|\le192$, its values at momenta $(1,0,0,0)$ and $(2,0,0,0)$ are approximately $-0.00205245$ and $-0.00643255$. The plot gives the convergence of the relative coefficients and the growth of the unsubtracted variance. This establishes the issue for the stated Gaussian reference even after the connection has been separated as an auxiliary field. A measure for the interacting propagating geometry requires separate control (DS-G97z).

<!-- CLAIMS: C-016 -->
![Fourier cutoff dependence of the quadratic metric term and its finite relative two-point coefficients.](sl2_metric_composite_figure.pdf)
