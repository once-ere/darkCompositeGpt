# Reflection positivity fails for the differentiable correlated SL2 geometry

## A bounded observable of spacelike geometry

<!-- CLAIMS: C-001 -->
For a positive Euclidean geometry law on a unit time circle, time reflection $\theta$ sends $t$ to $-t$ modulo one. Reflection positivity requires $\mathbb E[\overline{F(\theta\omega)}F(\omega)]\ge0$ for every bounded observable $F$ depending only on the fields at $0<t<1/2$. Here $\omega$ denotes a field configuration, and the requirement is that the expectation be real and nonnegative. The same inequality is necessary if a complex functional is proposed as a Euclidean state. The scalar coframe volume is $v(t,\mathbf x)=\det E(t,\mathbf x)>0$ in the oriented coframe chart. Under reflection view it as a positive volume density, so its scalar value is evaluated at the reflected point. Let $X(t)=\int_{\mathbb T^3}\log v(t,\mathbf x)\,d^3\mathbf x$. It is a gauge-invariant scalar observable under proper spin-frame changes, since the associated Lorentz matrices have determinant one (DS-G99i).

<!-- CLAIMS: C-002 -->
Assume that $X(t)$ is differentiable at $t=0$ almost surely and $X'(0)$ is nonzero with positive probability. For fixed $L>0$ let $T_L(r)=\max(-L,\min(r,L))$ be the odd continuous clipping function. At $0<h<1/4$ use the bounded positive-time observable
$$
F_h=T_L\!\left(\frac{X(2h)-X(h)}h\right).
$$
As $h\to0$, $F_h$ tends almost surely to $T_L(X'(0))$, while $F_h\circ\theta$ tends to its negative. Differentiability at zero alone suffices, since each quotient is the difference of two quotients about zero. The integrands are bounded by $L^2$, so their reflected expectations tend to $-\mathbb E[T_L(X'(0))^2]$, a strictly negative number. Thus this differentiable volume law fails reflection positivity. No time-translation or reflection symmetry of the probability measure is needed for the test (DS-G99i).

## Application to the determinant-weighted theory

<!-- CLAIMS: C-003 -->
In the correlated coframe chart $E=\left(\begin{smallmatrix}e^l&u^\mathsf T T\\0&T\end{smallmatrix}\right)$, with $u=z/\sqrt{1+|z|^2}$ and positive triangular diagonal, $\log v$ is $l$ plus the three log diagonals of $T$. Each of these coordinates has a real Gaussian Fourier expansion with independent real amplitudes of variance $(1+4\pi^2|k|^2)^{-8}$ for $k\in\mathbb Z^4$. Summability of the expected absolute coefficients after applying two derivatives gives sample paths that are twice continuously differentiable. Integrating over space retains only spatial wave vector zero. The temporal derivative $X'(0)$ is a centered real Gaussian of variance
$$
\sigma_D^2=8\sum_{n=1}^\infty (2\pi n)^2(1+(2\pi n)^2)^{-8}>0 .
$$
Each of the four independent coframe coordinates contributes the two signs of each nonzero temporal Fourier mode (DS-G99a, DS-G99i).

<!-- CLAIMS: C-004 -->
All of the positive correlated laws considered here are equivalent to that reference, meaning they have exactly the same sets of probability zero. Their densities are strictly positive and finite almost surely. This holds when the geometry has volume and curvature weights and when it also has the fixed-scale determinant weight and the homogeneous pairing cost. Indeed the finite Pauli–Villars trace is real and finite on each sample, and the positive determinant multiplier is its exponential. Consequently the nonzero derivative event, which has reference probability one, is preserved under those weights. The reflected test is negative for every such positive choice of couplings, including at a positive homogeneous neutral saddle. For any fixed choice of the positive weights and a real curvature and volume phase sufficiently near zero, one fixed bounded test remains negative in real part by continuity of the normalized expectation and nonzero normalization near the positive law (DS-G99f, DS-G99g, DS-G99i).

## Check and scope

<!-- CLAIMS: C-005 -->
For the Gaussian reference the unbounded difference quotient also has a finite reflected expectation. Its value is $[C(4h)-2C(3h)+C(2h)]/h^2$, where $C(t)=\mathbb E_0[X(t)X(0)]$. Summing the temporal cosine series gives $\sigma_D^2\simeq4.382202130832\times10^{-11}$. At $h=0.01$ the reflected expectation of the unbounded quotient is about $-4.303148570301\times10^{-11}$, or $-0.981960311695$ times the derivative variance. This checks the sign and approach to the limit in the reference. The clipped proof gives the exact obstruction for the interacting laws. It attributes the failure to the differentiable random time dependence of a gauge-invariant scalar, while leaving reference measures with a different time regularity open (DS-G99i).
