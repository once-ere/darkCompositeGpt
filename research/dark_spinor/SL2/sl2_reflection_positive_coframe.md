# A reflection-positive interacting continuum for conformal coframes

## A Gaussian reference with different time and space derivatives

<!-- CLAIMS: C-001 -->
A coframe is a basis of one-forms at each point. Consider the Euclidean conformal family $e^a=e^{\phi}\,dx^a$, in which a real scalar field $\phi$ controls the scale of all four one-forms. The metric is $e^{2\phi}\delta_{\mu\nu}$ and the volume is $V[\phi]=\int e^{4\phi}d^4x$. Work on a Euclidean time circle of length $L=8$ and a spatial three-torus of side $2\pi$, in fixed reference units. This model treats time and space differently. It retains the second-order time operator of a free oscillator at each spatial Fourier momentum and uses higher spatial derivatives for regularity (DS-G98c, DS-G98d).

<!-- CLAIMS: C-002 -->
For spatial Fourier label $\mathbf k\in\mathbb Z^3$, set $\omega_{\mathbf k}=(1+|\mathbf k|^2)^6$. For time Fourier label $n\in\mathbb Z$, the centered Gaussian law has covariance eigenvalue $[(2\pi n/L)^2+\omega_{\mathbf k}^2]^{-1}$ in the orthonormal Fourier basis. Equivalently, writing $\phi(t,\mathbf x)=(2\pi)^{-3/2}\sum_{\mathbf k}X_{\mathbf k}(t)e^{i\mathbf k\cdot\mathbf x}$, the modes are independent apart from the reality relation $X_{-\mathbf k}=\overline{X_{\mathbf k}}$. For a complex spatial mode, $\mathbb E[X_{\mathbf k}(t)\overline{X_{\mathbf k}(s)}]=C_\omega(t-s)$, extended periodically from the formula below, with $\omega=\omega_{\mathbf k}$ (DS-G98d).

<!-- CLAIMS: C-003 -->
$$
 C_\omega(t)=\frac{e^{-\omega t}+e^{-\omega(L-t)}}{2\omega(1-e^{-\omega L})}.
$$

<!-- CLAIMS: C-004 -->
This formula follows by summing the line covariance $e^{-\omega|t|}/(2\omega)$ over integer shifts of $L$. Equivalently, its Fourier coefficient at frequency $2\pi n/L$ is $L^{-1}[(2\pi n/L)^2+\omega^2]^{-1}$ (DS-G98d).

## Removing the temporal and spatial cutoffs

<!-- CLAIMS: C-005 -->
For any mode, the variance is bounded by a constant times $\omega^{-1}$. The variance of the increment over a time difference $\delta t$ is also bounded by a constant times $|\delta t|$, as follows by differentiating $C_\omega$ on the positive time half-circle. A centered Gaussian variable with variance $\sigma^2$ has fourth moment $3\sigma^4$. The resulting increment estimate gives a continuous version of each mode by the Kolmogorov continuity theorem (DS-G98d).

<!-- CLAIMS: C-006 -->
For uniform convergence of the spatial Fourier series, consider the dyadic time grids with $2^\ell$ intervals at level $\ell$. Approximate each time by dyadic points and telescope between successive levels. At level $\ell$, the expected maximum absolute Gaussian increment is bounded by a constant times $\sqrt{1+\ell}\min(\omega^{-1/2},2^{-\ell/2})$. This follows from the bound $\sigma\sqrt{2\log(2N)}$ on the expected maximum of $N$ centered real Gaussian magnitudes whose variances are at most $\sigma^2$. The bound uses the Gaussian moment-generating function and holds for correlated increments. For a complex mode apply it to the real and imaginary parts. Adding the base-point expectation of order $\omega^{-1/2}$ and summing the dyadic estimate, splitting at $\ell$ of order $\log_2(2+\omega)$, bounds the expected time supremum of a mode by a constant times $(1+\log(2+\omega))^{3/2}/\sqrt\omega$. This sum of expected suprema is finite even after weighting the spatial modes by $1+|\mathbf k|$. Indeed $\omega_{\mathbf k}$ grows as $|\mathbf k|^{12}$ while there are of order $r^2$ spatial labels per radial shell of radius $r$ in three dimensions (DS-G98d).

<!-- CLAIMS: C-007 -->
It follows that the spatial series and its first spatial derivatives converge absolutely uniformly almost surely. Thus the field is jointly continuous and continuously differentiable in space. To exhibit finite cutoffs in all four Fourier directions, truncate spatial modes at $|\mathbf k|\le N$, and take the arithmetic mean of the first $M+1$ temporal Fourier partial sums. This temporal mean is convolution with the nonnegative normalized Fejér kernel and converges uniformly on continuous functions of time. It is a contraction in the supremum norm. Applying the contraction to the uniform spatial error and using uniform continuity on the compact space-time torus gives joint convergence as $N,M\to\infty$. The same holds for the first spatial derivatives. The conformal coframe is therefore continuous and invertible in the limit (DS-G98d).

<!-- CLAIMS: C-008 -->
Now take $\lambda>0$ and multiply the Gaussian probability by $\exp[-\lambda V[\phi]]$, dividing by its expectation to normalize. This adds a local volume interaction. For the cutoff laws use the same weight evaluated at the finite Fourier approximations. The volume converges almost surely by uniform field convergence. The weights lie in $(0,1]$, so the normalizers converge to a positive number and the normalized weights converge in $L^1$. This proves convergence of the interacting expectations of all bounded continuous coframe observables. The full scalar law is non-Gaussian. Conditional on the nonconstant modes $Y$, the constant mode $u$ has density proportional to $\exp[-L(2\pi)^3u^2/2-\lambda e^{4u}V[Y]]$. The logarithm is nonquadratic whereas a conditional law of a jointly Gaussian scalar and field is Gaussian (DS-G98d).

## Reflection positivity after adding the volume interaction

<!-- CLAIMS: C-009 -->
Time reflection $\theta$ replaces $t$ by $-t$ modulo $L$. Reflection positivity means $\mathbb E[\overline{F(\theta\phi)}F(\phi)]\ge0$ for bounded observables $F$ depending only on $0<t<L/2$. For $t,s$ in that interval the reflected oscillator kernel is $C_\omega(t+s)$. Its numerator is the sum of the two products $e^{-\omega t}e^{-\omega s}$ and $e^{-\omega(L/2-t)}e^{-\omega(L/2-s)}$. Hence it is a positive semidefinite Gram kernel. Summing over the independent spatial modes gives a positive semidefinite reflected covariance for all real linear probes supported in the positive half-circle (DS-G98d).

<!-- CLAIMS: C-010 -->
To see why this gives the Gaussian inequality for general observables, take exponentials $\exp[i\phi(f)]$ of real linear probes $\phi(f)$ in the positive time half. The matrix of their reflected products has entries $\exp[-C(f_i,f_i)/2]\exp[C(\theta f_i,f_j)]\exp[-C(f_j,f_j)/2]$, where $C$ is the Gaussian covariance. The entrywise exponential of the positive semidefinite reflected matrix is positive semidefinite by the power series and the Schur product theorem. The diagonal factors preserve that property. Finite linear combinations of such exponentials are dense in the $L^2$ space of positive-time observables by uniqueness of the Fourier transform on finite collections of probes and approximation by cylinder functions. Cauchy–Schwarz controls the reflected form under $L^2$ limits. Thus the reference Gaussian law is reflection positive (DS-G98d).

<!-- CLAIMS: C-011 -->
Split $V=V_++V_+\circ\theta$, with $V_+$ the volume integral over the positive time half. The boundaries have zero time measure. If $F$ is a positive-time observable, then $e^{-\lambda V_+}F$ is also one. Its reference reflected form equals the numerator of the interacting reflected form. The positive normalizer leaves the sign unchanged. Consequently the limiting interacting law satisfies reflection positivity for every $\lambda>0$ (DS-G98d).

<!-- CLAIMS: C-012 -->
As an example from the reference law, take the spatially constant oscillator, with $\omega=1$, and times $1/4$ and $5/4$. Its reflected covariance at the mixed time sum $3/2$ is about $0.112354490403$. The two-time reflected covariance determinant is about $0.000463617713$. The Rust and Wolfram programs evaluate this example by different representations (DS-G98d).

<!-- CLAIMS: C-013 -->
![Two-time reflected covariance determinant of the reference oscillator, with the first time fixed at one quarter (DS-G98d).](sl2_reflection_positive_coframe_figure.pdf)

<!-- CLAIMS: C-014 -->
This result removes spatial and temporal cutoffs for a reflection-positive interacting conformal sector on a compact Euclidean geometry. The high spatial derivative operator is part of the model and the time direction is distinguished. The result leaves open the recovery of spacetime symmetry, fluctuating coframe directions beyond the conformal family, and the noncompact $\mathrm{SL}(2,\mathbb C)$ link measure (DS-G98d).
