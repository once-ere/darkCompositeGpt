# Removing the quartic cutoff term in the projected Gaussian gap equation

## Action and spectral matching

<!-- CLAIMS: C-001 -->
Work with a flat four-dimensional Euclidean reference and a real pair field $\phi=(\sigma,\pi)$. Let $m>0$ be the stationary radius fixed by the independently matched contact term. Write $\chi=|\phi|^2-m^2$. Let $D_\sigma(s),D_\pi(s),D_T(s)$ be the positive per-component covariances of amplitude, phase and transverse vector fluctuations at the homogeneous field $(m,0)$, with $s$ denoting squared Euclidean transfer. Define the real self-adjoint Fourier multiplier $\delta$ by $\delta(s)=D_\sigma(s)^{-1}-D_\pi(s)^{-1}$ and set $\delta_0=\delta(0)=D_\sigma(0)^{-1}$. The background stationarity and Hessians have already been matched by operators that respect common rotations of $\phi$. The purpose here is to adjust a third derivative of that action, which controls how the Hessian changes when the background is moved (DS-B98d, DS-B98i, DS-B98j).

<!-- CLAIMS: C-002 -->
At each finite regulator add the invariant per-component correction
$$
S_3=-\frac{1}{16m^4}\langle\chi^2,\delta\chi\rangle .
$$

<!-- CLAIMS: C-003 -->
The brackets denote the real field pairing. For a finite Fourier regulator, project each product to the retained field space before pairing. Since $\chi=0$ at the stationary circle, the correction begins at degree three in field increments, so the linear term and Hessian there are zero. Rotation symmetry is exact since $\chi$ is invariant. The correction has at most sixth-degree growth in the fields. At a fixed regulator the previous positive $(|\phi|^2-m^2)^6$ stabilizer has degree twelve and, together with the gradient and vector stabilizers, can again be chosen to make the finite-dimensional reference integral normalizable. The cubic term also preserves the positive normal Hessian, so the original compact stationary circle remains a local minimum and the dominance argument for choosing stabilizers applies on its exterior (DS-B98d, DS-B98j).

## Which derivative changes

<!-- CLAIMS: C-004 -->
Let $\rho$ be a homogeneous amplitude increment, $a$ a general amplitude increment and $p$ a phase increment about $(m,0)$. The cubic part of $S_3$ is $-(2m)^{-1}\langle a^2,\delta a\rangle$ for the full amplitude increment $a$. Substitute $a+\rho$ and retain terms proportional to $\rho$ and quadratic in $a$. The resulting coefficient in the action is $-\rho[\delta_0\langle a,a\rangle+2\langle a,\delta a\rangle]/(2m)$. A Hessian has an extra factor of two compared with the quadratic coefficient in the action. Consequently the derivative of an amplitude Hessian eigenvalue shifts by $-(2\delta(s)+\delta_0)/m$. The phase and vector derivatives are zero because the cubic part involves only the amplitude field. Rust checks the Hessian and directional derivatives on three sites. Wolfram verifies them, including the invariance under an exact rational rotation (DS-B98j).

<!-- CLAIMS: C-005 -->
Let $\Lambda$ be the Pauli–Villars mass scale, $t=x(1-x)$ for $0\le x\le1$, and $(c_0,c_1,c_2)=(1,-2,1)$. Write
$$
J'(m;s)=-\frac{m}{8\pi^2}\int_0^1\sum_{j=0}^2
 \frac{c_j}{m^2+t s+j\Lambda^2}\,dx
$$
for the mass derivative of the regularized squared-denominator integral. The resulting matched pair derivatives are $2(s+4m^2)J'(m;s)$ for amplitude and $\delta_0/m+2sJ'(m;s)$ for phase. In particular the term proportional to $\delta(s)$ that previously produced a quartic cutoff divergence is canceled pointwise at every retained transfer (DS-B98i, DS-B98j).

## Remaining cutoff term

<!-- CLAIMS: C-006 -->
Let $G_{\rm G}^{(3)}(L,\Lambda)$ be the derivative in the uniform amplitude of the Gaussian fluctuation effective potential per unit volume after this correction. The outer radial measure is $k^3 dk/(16\pi^2)$ after the factor of one half from the trace logarithm. The integrand inside this measure is the sum of the three covariance times Hessian-derivative products, with vector multiplicity three. The fixed prescribed covariances obey $sD_j(s)\to S_j$, where $S_j$ is the finite total positive spectral weight of channel $j$. The remaining terms are at most $O(L^2(1+\log L))$ uniformly in $\Lambda$, since the common Pauli–Villars sum is bounded by the light mass denominator and the vector derivative is bounded independently of momentum and $\Lambda$ (DS-B98h, DS-B98i, DS-B98j).

<!-- CLAIMS: C-007 -->
Assume $\Lambda/L$ tends to a strictly positive finite number or to infinity. Set $k=Lu$ with $0<u\le1$. At each such $u$, the heavy denominator integrals in $k^2 J'(m;k^2)$ stay bounded. The light integral obeys $s\int_0^1(m^2+ts)^{-1}dx=2\log(s/m^2)+O(1)$ for large $s$. It follows that both pair derivatives divided by $\log L$ tend to $-m/\pi^2$. To exchange limit and integration, use $k^2 D_j(k^2)\le S_j$ and the heavy-mass-independent bound $|(s+4m^2) J'(m;s)|\le C(1+\log(1+s/m^2))$. On the rescaled strip these give an integrable constant times $u$ for $L$ sufficiently large. For the vector part, dividing the uniform $O(L^2)$ bound by $L^2\log L$ gives zero. Therefore
$$
\lim_{L\to\infty}\frac{G_{\rm G}^{(3)}(L,\Lambda)}{L^2\log(L/m)}
  =-\frac{m(S_\sigma+S_\pi)}{32\pi^4}.
$$

<!-- CLAIMS: C-008 -->
This coefficient is approximately $-0.027759485422$ in the numerical spectral reference. The divergence still requires gap retuning and control of the other interacting derivatives. The freedom to change this power without changing any of the three leading spectra shows why an interacting continuum condition must specify more than the leading inverse functions. This correction is part of a flat reference action with a specified finite regulator. The derivation does not establish a continuum measure for general coframes and noncompact links (DS-B98d, DS-B98j).

## Reference and replay values

<!-- CLAIMS: C-009 -->
For $m=0.5$, put $\ell=\log(\nu/(4m^2))\ge0$, $\beta=\sqrt{1-e^{-\ell}}$, and $R_0=(-2+\beta[\ell+2\log(1+\beta)])/(8\pi^2)$. The densities of the two continuous measures in $d\ell$ are $I_j/[\pi(R_j^2+I_j^2)]$, with $R_\sigma=.02-.05e^{-\ell}-\beta^2R_0$, $R_\pi=.02-R_0$, $I_\sigma=\beta^3/(8\pi)$ and $I_\pi=\beta/(8\pi)$. The phase measure also has mass $50$ at $\nu=0$. Their total weight is approximately $173.057679522086$. In the finite three-site check use constant and mean-zero multiplier eigenvalues $0.08$ and $0.17$, and choose the amplitude direction $(0.2,-0.4,0.2)$. The derivative shift along that normalized convention for the quadratic form is $-0.2016$ for the stated unscaled direction (DS-B99q, DS-B98j).
