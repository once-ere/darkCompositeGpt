# Temporal Einstein–Cartan curvature in the reflection-positive SL2 sector

## Defining temporal curvature on rough paths

<!-- CLAIMS: C-001 -->
Use the unit time circle and unit spatial three-torus, with the zero-shift coframe $E=\operatorname{diag}(e^l,T)$ and temporal gauge $A_0=0$. Here $T$ is an upper triangular real three-by-three matrix with positive diagonal. With frame metric $\eta=\operatorname{diag}(1,-1,-1,-1)$ this is a spacelike slicing. The real coframe chart coordinates and all real coordinates of the three traceless spatial connection matrices have independent Gaussian oscillators in an orthonormal real spatial Fourier basis. For spatial wave vector $k$ put $\omega_k=(1+4\pi^2|k|^2)^6$. The covariance has frequency weights $[(2\pi n)^2+\omega_k^2]^{-1}$ at temporal wave number $n\in\mathbb Z$. These fields are continuous in time and continuously differentiable in space. Write $\mathbb E_0$ for the Gaussian expectation (DS-G99j, DS-G99k).

<!-- CLAIMS: C-002 -->
Write $A_i=(q_i+i r_i)\cdot\boldsymbol\sigma$, where $q_i,r_i\in\mathbb R^3$ and $\sigma_a$ are the Pauli matrices. For a traceless spin matrix $f$ the Lorentz action $L(f)$ on Hermitian matrices is $X\mapsto fX+Xf^\dagger$ in the basis $I,\boldsymbol\sigma$. Its raised time–space entry is $L(f)^0{}_a\eta^{aa}=-2\operatorname{Re} f_a$, where $f_a$ is the coefficient of $\sigma_a$. The temporal curvature is $F_{0i}=\partial_t A_i$ in temporal gauge. In the scalar Einstein–Cartan contraction the two orientations give a factor two. The inverse coframe time entry $e^{-l}$ cancels $e^l$ in the volume density. Therefore the temporal part of the curvature action pairs the boost derivative with the polynomial cofactor coefficient
$$
R_{\rm t}=\sum_{i,a}\langle b_{ia},\partial_t q_i^a\rangle,\qquad
b_{ia}=-4\det T\,(T^{-1})^i{}_a .
$$
The right-hand side is defined as a Gaussian distribution pairing rather than as an integral of a pointwise time derivative (DS-G99k).

<!-- CLAIMS: C-003 -->
For deterministic real $b$ in the square-integrable space on the four-torus, the variance of $\langle b,\partial_t q\rangle$ is
$$
\sum_{n,k}|\widehat b(n,k)|^2\frac{(2\pi n)^2}{(2\pi n)^2+\omega_k^2}
\ \le\ \|b\|_2^2 .
$$
This follows from the oscillator spectral covariance and defines the pairing by completion from smooth tests. For the coframe coefficients in the temporal action, condition on the coframe, independently of the boost fields under the Gaussian reference. The bound then applies samplewise to the continuous coefficients, and summing over the nine independent boost coordinates defines $R_{\rm t}$ as a finite real random variable (DS-G99k).

<!-- CLAIMS: C-004 -->
One simultaneous cutoff uses finite spatial Fourier sets and temporal Fejér averages for both fields before differentiating the spin connection. By self-adjointness of the Fourier multipliers the truncated pairing is the full conditional Gaussian pairing against the truncated cofactor with the same multiplier applied to the test. The cofactor converges uniformly and the multipliers converge strongly on square-integrable functions. Therefore the effective test converges in that norm almost surely. The conditional variance bound implies convergence in probability of the temporal action, by applying conditional Chebyshev and domination by one to its conditional error probability. This prescribes cutoff removal without pointwise $\partial_t A_i$ (DS-G99j, DS-G99k).

## Splitting the interaction under reflection

<!-- CLAIMS: C-005 -->
Let $\theta$ reflect time, acting by even pullback on the coframe chart and spatial connection coordinates. Define $R_+$ using the tests $1_{0<t<1/2}b_{ia}$. The pairing is measurable in the positive-time fields. Indeed each test can be approximated, conditional on the coframe, by time-smooth tests supported in the positive half, built from the coframe there. Integration by parts then uses only the boost field in that half, and the conditional variance bound passes measurability to the limit. The complementary pairing satisfies $R_-=-(R_+\circ\theta)$ because the time derivative changes sign. Hence the entire temporal action is $R_{\rm t}=R_+-R_+\circ\theta$ (DS-G99k).

<!-- CLAIMS: C-006 -->
Let $v=e^l\det T$, $V=\int v$, and $I_{\rm sp}=\int v\sum_{1\le a<b\le3}\operatorname{tr}(F_{ab}^\dagger F_{ab})$, where $F_{ab}$ contracts the spatial curvature $\partial_i A_j-\partial_j A_i+[A_i,A_j]$ with the inverse spatial coframe. Let $R_{\rm sp}=\int 2v\sum_{1\le a<b\le3}L(F_{ab})^a{}_c\eta^{cb}$ be the spatial Einstein–Cartan scalar in the same convention. Each selected raised Lorentz entry has magnitude at most $\sqrt2\|F_{ab}\|_F$ with $\|F_{ab}\|_F^2=\operatorname{tr}(F_{ab}^\dagger F_{ab})$. Cauchy–Schwarz over three planes and the volume integral gives $|R_{\rm sp}|\le2\sqrt6\sqrt{VI_{\rm sp}}$, also on each time half. Use real $\alpha,\beta$, $\kappa>0$, and $\lambda\ge6\beta^2/\kappa$. Then the weight
$$
W=\exp[-\lambda V-\kappa I_{\rm sp}+\beta R_{\rm sp}+i\alpha R_{\rm t}]
$$
has $|W|\le1$, by the scalar inequality $2\sqrt6|\beta|\sqrt{VI_{\rm sp}}\le\kappa I_{\rm sp}+6\beta^2 V/\kappa$. The spatial scalar uses a real coefficient in the weight and the temporal scalar uses an imaginary one (DS-G99k).

<!-- CLAIMS: C-007 -->
Put $W_+=\exp[-\lambda V_+-\kappa I_{{\rm sp},+}+\beta R_{{\rm sp},+}+i\alpha R_+]$, where the plus subscript on an ordinary integral restricts it to the positive half. Then $W=W_+\overline{W_+\circ\theta}$. This factorization and the reflection-positive oscillator reference give $\mathbb E_0W\ge0$. At $\alpha=0$ the weight is everywhere positive, so the normalizer is positive and stays positive for sufficiently small $|\alpha|$ by continuity. At every parameter value where it is positive, the complex weighted reflected form of a positive-half observable $F$ is the Gaussian reflected form of $W_+F$ divided by that normalizer. It is therefore nonnegative (DS-G99j, DS-G99k).

<!-- CLAIMS: C-008 -->
The spatial integrals converge with spatial grid and Fourier refinement and uniform convergence of the spatial derivatives. The temporal pairing converges in probability by the conditional construction. Since the complex weights are uniformly bounded by one, they converge in first mean and their normalized laws converge on bounded continuous tests at nonzero normalizer. Edge transports and fixed Wilson traces retain the convergence from uniformly continuous coefficients in the temporal gauge. The limiting Wilson trace marginals are tight in absolute variation. This construction adds the temporal curvature term to the reflection-positive sector. It uses a real spatial curvature coefficient, retains the positive spatial curvature norm, and uses orthogonal slicing with zero temporal spin connection (DS-G99j, DS-G99k).

## Numerical check of the derivative covariance

<!-- CLAIMS: C-009 -->
For a spatially constant test and the oscillator of frequency $\omega=1$, the indicator of the positive half gives a pairing equal to the half-circle increment. Its variance is $2(C_\omega(0)-C_\omega(1/2))=\tanh(\omega/4)/\omega\simeq0.244918662404$. For the test $\cos(2\pi t)$ at the same oscillator frequency, the variance is $(2\pi)^2/[2((2\pi)^2+\omega^2)]\simeq0.487647738484$. With phase coefficient $0.3$ this deterministic-test Gaussian phase has normalizer approximately $0.978294873024$. These checks concern the conditional pairing with prescribed tests rather than evaluating the normalizer of the interacting coframe law (DS-G99k).
