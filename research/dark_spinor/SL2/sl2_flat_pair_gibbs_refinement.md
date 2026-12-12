# Four-dimensional flat refinement of a heat-smoothed interacting pair measure

## Reference fields and lattice

<!-- CLAIMS: C-001 -->
Fix the periodic box $\mathbb T^4=(\mathbb R/2\pi\mathbb Z)^4$ with volume $\mathcal V=(2\pi)^4$. Fix the mean pair field at $(m,0)$, where $m>0$. Write its two mean-zero fluctuations as $u=(a,b)$, the radial amplitude and the perpendicular phase. For a squared momentum $s$, take the positive Gaussian covariance multipliers $D_\sigma(s)/N,D_\pi(s)/N$, with fermion component count $N$. Each $D_j$ is the integral of $(s+\nu)^{-1}$ against a finite positive measure of total weight $S_j$ in squared spectral mass $\nu$. The phase may have a massless atom because the constant fluctuation is excluded. Rotating the fixed mean and the two axes together gives the corresponding rotated law (DS-B99q, DS-B98n, DS-B98o).

<!-- CLAIMS: C-002 -->
For odd mesh size $n$, let $h=2\pi/n$, and choose the Fourier modes $k\in\mathbb Z^4$ with $|k_i|\le(n-1)/2$. The nearest-neighbor positive Laplacian has symbol $\lambda_h(k)=4h^{-2}\sum_i\sin^2(hk_i/2)$. Use Fourier modes $e^{ik\cdot x}/\sqrt{\mathcal V}$ with its real equivalent, and use the counting measure weighted by $h^4$ on the grid. For each nonzero mode take covariance $D_j(\lambda_h(k))/N$ and heat multiplier $e^{-t\lambda_h(k)}$ at fixed $t>0$. Denote the smoothed field by $Y_h=H_{t,h}u_h$ and the original Gaussian law by $\mathbb P_{0,h}$. For coupling $\gamma>0$ define the quartic, the normalization and the interacting probability law by
$$
A_h=h^4\sum_{x\ {\rm on\ the\ mesh}}|Y_h(x)|^4,\qquad
Z_h=\mathbb E_{0,h}e^{-\gamma A_h},\qquad
d\mathbb P_{\gamma,h}=Z_h^{-1}e^{-\gamma A_h}d\mathbb P_{0,h}.
$$

<!-- CLAIMS: C-003 -->
The norm is the usual Euclidean norm on the pair. The added interaction is invariant under a common rotation and begins at fourth order in fluctuations. The leading Gaussian Hessians at the chosen mean are therefore unchanged. The normalized law integrates every nonzero pair mode on each mesh (DS-B98o).

## Refinement with positive heat time

<!-- CLAIMS: C-004 -->
Couple the Gaussian laws by assigning the same independent real standard normal coordinates to the common real Fourier modes. The basic lattice bound is $4|k|^2/\pi^2\le\lambda_h(k)\le |k|^2$, since $|hk_i/2|\le\pi/2$. The symbols at each fixed $k$ converge to $|k|^2$. The spectral bound $D_j(s)\le S_j/s$ for $s>0$ gives an integrable dominating sum in the mean-square norm of $H^{-2}(\mathbb T^4)$. Here $H^r$ is the Sobolev space with squared Fourier weight $(1+|k|^2)^r$. Thus the underlying fluctuations converge in Gaussian mean square in $H^{-2}$. With the heat multiplier present, the dominating Fourier sum has an additional exponential in $|k|^2$. It gives mean-square convergence of $Y_h$ in $H^r$ for every finite $r$ (DS-B98o).

<!-- CLAIMS: C-005 -->
The same convergence holds in fourth mean for the smoothed fields by the Gaussian bound $\mathbb E\|X\|^4\le3(\mathbb E\|X\|^2)^2$ for a centered Hilbert-space Gaussian $X$. For $r>3$, the $H^r$ norm bounds the $C^1$ norm by Cauchy–Schwarz on the Fourier coefficients. The error between the grid sum and the integral of $|Y_h|^4$ is bounded by a constant times $h\|Y_h\|_{C^1}^4$. The difference between the integrals of $|Y_h|^4$ and $|Y|^4$ tends to zero in first mean by Hölder's inequality and fourth-mean convergence. Consequently $A_h$ converges in first mean to $A=\int_{\mathbb T^4}|Y|^4d^4x$ where $Y=H_tu$ for the continuum Gaussian with symbol $|k|^2$ (DS-B98o).

<!-- CLAIMS: C-006 -->
Since the densities before normalization lie in $[0,1]$, the convergence of the actions gives convergence of the densities in first mean. Jensen's inequality gives a strictly positive uniform lower bound on $Z_h$ from the uniform bound on $\mathbb E_{0,h}A_h$. Under the coupling, a bounded continuous function of the fields converges in first mean because the fields converge in probability. Combining this with first-mean convergence of the weights and convergence of the normalizers gives convergence of expectations of bounded continuous functions of the Fourier-extended $H^{-2}$ fields to $Z^{-1}e^{-\gamma A}d\mathbb P_0$. This is an interacting measure in the sense that its density with respect to the Gaussian is nonconstant. Conditional on all but any one nonzero real amplitude Fourier coordinate, $A$ is a quartic polynomial in that coordinate with strictly positive leading coefficient. This follows by integrating the fourth power of its heat-smoothed basis function. The conditional Gaussian coordinate has nonzero variance (DS-B98o).

## Numerical refinement check

<!-- CLAIMS: C-007 -->
Let $v_\sigma,v_\pi$ denote the variances of the two smoothed fields at a site. For channel $j$, the variance is $(N\mathcal V)^{-1}\sum_{k\ne0}e^{-2t\lambda_h(k)}D_j(\lambda_h(k))$. The even Gaussian moments and independence give $\mathbb E_{0,h}A_h=\mathcal V(3v_\sigma^2+2v_\sigma v_\pi+3v_\pi^2)$, and $Z_h\ge\exp[-\gamma\mathbb E_{0,h}A_h]$. The continuum formula is the same with the continuum Fourier symbol. At $t=0.25$, $\gamma=0.2$, $m=0.5$ and $N=3$, the continuum variances are approximately $0.044566558057$ and $0.178878086021$. The mean quartic is about $183.74410016$ and the Jensen lower bound on $Z$ is about $1.09696\times10^{-16}$. The bound is conservative and is the only normalization quantity calculated here (DS-B99q, DS-B98o).

<!-- CLAIMS: C-008 -->
For reproducibility write $\ell=\log(\nu/(4m^2))$, $\beta=\sqrt{1-e^{-\ell}}$, $R_0=(-2+\beta[\ell+2\log(1+\beta)])/(8\pi^2)$, $R_\sigma=.02-.05e^{-\ell}-\beta^2R_0$, $R_\pi=.02-R_0$, $I_\sigma=\beta^3/(8\pi)$ and $I_\pi=\beta/(8\pi)$. The continuous measures have densities $I_j/[\pi(R_j^2+I_j^2)]$ in $d\ell$. The phase has additional weight $50$ at $\nu=0$. The Rust and Wolfram checks sum the nonzero modes and compare mesh refinement. They concern the selected flat pair action on a finite physical volume at fixed $t>0$. Its quartic is an additional smoothed interaction. The construction does not integrate fluctuating coframes or gauge connections, and the fixed mean is an input rather than a computed gap (DS-B99q, DS-B98o).
