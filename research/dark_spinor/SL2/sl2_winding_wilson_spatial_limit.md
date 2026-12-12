# Winding Wilson traces when spatial smoothing is removed

## A fixed winding loop in the noncompact Cartan subgroup

<!-- CLAIMS: C-001 -->
Consider the unit four-torus with temporal gauge and a connection taking values in the one-dimensional real span of $\sigma_3=\operatorname{diag}(1,-1)$, a noncompact direction in the Lie algebra of $\mathrm{SL}(2,\mathbb C)$. Write $A_1=a_1\sigma_3$ for the component tested by the loop, with $a_1$ real. For spatial momentum $p=2\pi k$, $k\in\mathbb Z^3$, give the real spatial Fourier modes of $a_1$ independent periodic time-oscillator covariances. Use frequency $\omega_\ell(p)=\sqrt{1+|p|^2}(1+\ell^2|p|^2)^2$, where $\ell\ge0$ is the smoothing length, and keep modes with $|p|\le M$. The equal-time variance of a spatial mode is $\coth(\omega_\ell(p)/2)/(2\omega_\ell(p))$, from the periodic image covariance. This tests removal of the high spatial frequency suppression while retaining the oscillator covariance structure (DS-G99m).

<!-- CLAIMS: C-002 -->
At a fixed time, take the closed path that winds once around the first coordinate circle at fixed other coordinates. The spinor transport is the path integral exponential in this commuting subgroup. With $X_{\ell,M}=\int_0^1 a_1(t,x_1,x_2,x_3)\,dx_1$, the Wilson trace is $2\cosh X_{\ell,M}$, invariant under all periodic spin-frame changes by conjugation at the base point. The integral selects the spatial indices with $k_1=0$, so $X_{\ell,M}$ is centered real Gaussian of variance
$$
v_{\ell,M}=\sum_{\substack{k_\perp\in\mathbb Z^2\\|2\pi k_\perp|\le M}}
  \frac{\coth(\omega_\ell(2\pi k_\perp)/2)}{2\omega_\ell(2\pi k_\perp)} .
$$
In this expression the two-dimensional momentum is embedded with first component zero (DS-G99m).

## Joint cutoff asymptotics

<!-- CLAIMS: C-003 -->
If $\ell\downarrow0$, $M\to\infty$ and $\ell M\to L\in(0,\infty]$, then
$$
\ell\,v_{\ell,M}\ \longrightarrow\
\frac{1}{4\pi}\int_0^L\frac{dr}{(1+r^2)^2}.
$$
To see this, set $q=\ell(2\pi k_\perp)$. On fixed annuli bounded away from zero, the summand divided by $\ell$ tends uniformly to $[2|q|(1+|q|^2)^2]^{-1}$. The two-dimensional momentum sum has mesh $2\pi\ell$. Its Riemann limit and the polar measure $2\pi r\,dr$ give the factor $1/(4\pi)$. The number of integer lattice points at radius between $m$ and $m+1$ is $O(1+m)$ by covering them with unit squares. This controls the innermost scaled disk by a constant times its radius plus $O(\ell)$, and the scaled tail beyond radius $R\ge1$ by $O(R^{-3})$. The bounds are uniform in the Fourier cutoff. The limiting coefficient is $1/16$ at $L=\infty$ (DS-G99m).

<!-- CLAIMS: C-004 -->
When $\ell M\to0$, including $\ell=0$ exactly, $v_{\ell,M}/M\to1/(4\pi)$. The smoothing factor tends uniformly to one below the cutoff. The unsmoothed sum scaled by $M$ converges by the same Riemann estimate on the unit disk, with the origin handled by the radial shell bound. In every joint path $\ell\downarrow0,M\to\infty$ the variance diverges even if the product $\ell M$ fails to converge. For $\ell>0$ the terms below $\min(M,\ell^{-1})$ have $\omega_\ell(p)\le 4\sqrt{1+|p|^2}$ and $\coth(\omega_\ell/2)\ge1$, and their sum grows at least proportionally to that radius. This includes any relative rate of the two regulators (DS-G99m).

## Consequences for a Wilson observable

<!-- CLAIMS: C-005 -->
As $v_{\ell,M}\to\infty$, the raw trace leaves every bounded set in reference probability because bounding $2\cosh X_{\ell,M}$ bounds $|X_{\ell,M}|$. For a normalized complex or positive law with uniformly bounded absolute density relative to the Gaussian reference, the absolute variation of its trace marginal on any fixed bounded set also tends to zero. The conclusion applies to unit-modulus phases with reference normalizers bounded away from zero (DS-G99m).

<!-- CLAIMS: C-006 -->
A deterministic scalar factor cannot yield a tight finite trace law carrying nonzero mass away from zero within that class. Write $\sigma=\sqrt{v_{\ell,M}}$. The normalized log trace $\sigma^{-1}\log(2\cosh X_{\ell,M})$ tends in law to the absolute value of a standard real Gaussian. This uses $0\le\log(2\cosh x)-|x|\le\log 2$. Any fixed annulus for a scalar-rescaled trace corresponds to a translating interval of width tending to zero in the normalized logarithm. Convergence to the continuous half-normal law forces the supremum of those interval probabilities to tend to zero. A uniform absolute density transfers the same bound to the reweighted law. For example, the Wick factor gives $\mathbb E_0[e^{-v_{\ell,M}/2}\cosh X_{\ell,M}]=1$ while the normalized random variable tends to zero in probability. Its mean alone therefore does not demonstrate a finite nonzero Wilson limit (DS-G99m).

<!-- CLAIMS: C-007 -->
This is a gauge-invariant obstruction in the commuting noncompact direction of the oscillator reference at relativistic large-momentum dispersion. It applies to that reference and the specified reweightings. It does not rule out changes in the interacting link correlations which alter the winding variance. At $L=8$ the smoothed limiting coefficient is approximately $0.062449147152$. At $\ell=1/80$ and $M=640$ the finite value of $\ell v_{\ell,M}$ is approximately $0.072011357916$. With zero smoothing and $M=800$ the finite ratio is about $0.080547374871$, approaching $1/(4\pi)\simeq0.079577471546$ (DS-G99m).
