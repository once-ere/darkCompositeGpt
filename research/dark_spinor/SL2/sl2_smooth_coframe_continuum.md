# A continuously differentiable interacting coframe and its reflection test

## Constructing a continuum law

<!-- CLAIMS: C-001 -->
A coframe assigns a basis of one-forms to each point. Write $e^a=e^a{}_\mu dx^\mu$ for its four one-forms, with coordinate index $\mu$ and basis index $a$. The example here is Euclidean and conformal. Work on the product of a time circle of length $L=64$ and a spatial three-torus of unit periods. All lengths are in fixed reference units. A real scalar field $\phi$ rescales the coordinate coframe by $e^a{}_\mu=e^\phi\delta^a{}_\mu$. At any point where $\phi$ is finite, the coframe is invertible and its volume element is $e^{4\phi}\,d^4x$. Set $V[\phi]=\int e^{4\phi}\,d^4x$. This family isolates the volume fluctuation discussed in the earlier coframe composite analysis (DS-G98c).

<!-- CLAIMS: C-002 -->
A centered Gaussian field is specified by its covariance, the kernel giving the expected product of its amplitudes at two points. Use $C=(1-\Delta_{\rm Lap})^{-6}$, where $\Delta_{\rm Lap}=\sum_\mu\partial_\mu^2$. For $n\in\mathbb Z^4$, the Fourier basis has wave vector $k=(2\pi n_0/L,2\pi n_1,2\pi n_2,2\pi n_3)$ and normalization $L^{-1/2}$. The covariance gives the Fourier amplitude variance $(1+|k|^2)^{-6}$. Choose opposite wave vectors to have conjugate coefficients, so the field is real. The sum of the expectations of the absolute Fourier amplitudes weighted by $1+|k|$ is bounded by a constant times $\sum_n(1+|n|)^{-5}$. The latter sum converges in four dimensions. Thus the field and its first partial derivatives are almost surely absolute uniformly convergent Fourier series. The resulting coframe and its inverse are continuously differentiable almost surely (DS-G98c).

<!-- CLAIMS: C-003 -->
Let $\phi_N$ retain the Fourier modes $|n|\le N$, and let $\mathbb E_0$ denote expectation with respect to the reference Gaussian law. For $\lambda>0$, weight the reference law by $W_N=\exp[-\lambda V[\phi_N]]$ and divide by $Z_N=\mathbb E_0 W_N$. Using the same Fourier coefficients at every $N$, uniform convergence gives $V[\phi_N]\to V[\phi]$. Since $0<W_N\le1$, dominated convergence gives $Z_N\to Z=\mathbb E_0\exp[-\lambda V[\phi]]>0$, and the normalized weights converge in $L^1$ on the common probability space. Together with the almost-sure coframe convergence, this gives convergence of expectations of every bounded continuous observable of the continuously differentiable coframe. The entire time-frequency and spatial Fourier cutoffs are removed in this statement (DS-G98c).

<!-- CLAIMS: C-004 -->
The resulting scalar law is non-Gaussian. Decompose $\phi=u+Y$ into the constant Fourier mode $u$ and the zero-mean field $Y$. In the reference law they are independent and $u$ has variance $1/L$. At fixed $Y$, the interacting density of $u$ is proportional to $\exp[-Lu^2/2-\lambda e^{4u}V[Y]]$. Its logarithm is nonquadratic for every $Y$, while the conditional law of a scalar Gaussian variable given a jointly Gaussian field is Gaussian. For the illustrative conditional profile $Y=0$, the mean of $u$ is approximately $-0.00444226$ at $\lambda=0.001$ and $-0.03822774$ at $\lambda=0.01$. These examples fix the nonconstant modes at zero (DS-G98c).

## A necessary condition for quantum reconstruction

<!-- CLAIMS: C-005 -->
Time reflection $\theta$ sends $t$ to $-t$ modulo $L$. Reflection positivity requires $\mathbb E[\overline{F(\theta\phi)}\,F(\phi)]\ge0$ for each observable $F$ depending only on the positive half of the time circle. This inequality is needed to give the state represented by $F$ a nonnegative squared norm under Euclidean reconstruction. Since $\phi$ is recovered locally from the coframe by taking one quarter of its log determinant, its spatial average $X(t)=\int_{\mathbb T^3}\phi(t,\mathbf x)d^3\mathbf x$ is a coframe observable. The reference covariance of $X$ is $C_L(t)=L^{-1}\sum_{n\in\mathbb Z}e^{2\pi i n t/L}[1+(2\pi n/L)^2]^{-6}$. For observations at $t_1=1/2$ and $t_2=3/2$, the reflected covariance matrix has entries $C_L(t_i+t_j)$ (DS-G98c).

<!-- CLAIMS: C-006 -->
On the line the covariance at mass parameter one is $e^{-|t|}P_6(|t|)$, where $7680P_6(z)=z^5+15z^4+105z^3+420z^2+945z+945$. It follows by starting with $e^{-\mu|t|}/(2\mu)$ and applying $-\partial_{\mu^2}/s$ to pass from inverse power $s$ to $s+1$, then setting $\mu=1$. Periodizing over shifts $jL$ gives $C_L$. At $t=1,2,3$ the unperiodized numerators $7680P_6(t)$ are $2431,5627,11853$. The negative determinant follows from $2431\cdot11853-5627^2<0$. In the periodic case the omitted images at these times change each unperiodized entry by less than $10^{-16}$. To obtain the bound, use $P_6(z)\le(1+z)^5$ for $z\ge0$ and the monotone decrease of $e^{-z}(1+z)^5$ for $z\ge61$, then sum over the two sequences of image distances bounded below by $64j-3$ for $j\ge1$. The resulting error preserves the sign (DS-G98c).

<!-- CLAIMS: C-007 -->
The explicit observable $F=X(3/2)-C_L(2)X(1/2)/C_L(1)$ has reflected expectation $C_L(3)-C_L(2)^2/C_L(1)\simeq-0.007595991406$ in the reference law. In the interacting law the expectation converges to this value as $\lambda$ decreases to zero. Indeed, the volume weights are bounded by one and converge almost surely to one, while the absolute product of the two reflected linear observables is Gaussian-integrable. Hence reflection positivity fails throughout some interval of strictly positive couplings adjacent to zero. The two conditional-profile benchmarks do not determine that interval (DS-G98c).

<!-- CLAIMS: C-008 -->
![Reflection test at Gaussian coupling. The second observation time varies and the first is fixed at one half. A ratio above one means the reflected two-by-two covariance matrix has a negative determinant (DS-G98c).](sl2_smooth_coframe_continuum_figure.pdf)

<!-- CLAIMS: C-009 -->
This provides an interacting Euclidean law on conformal coframes with the Fourier cutoffs removed. The laws at sufficiently small strictly positive volume coupling fail the quantum positivity condition. The higher inverse power was chosen to obtain continuously differentiable coframes. The conformal restriction, the specified scalar covariance and the volume weighting leave the full fluctuating $\mathrm{SL}(2,\mathbb C)$ connection and the quantum reconstruction problem open (DS-G98c).
