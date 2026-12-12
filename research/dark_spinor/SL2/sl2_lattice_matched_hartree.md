# Joint mesh and spatial heat removal in the matched pair equations

## Flat lattice closure

<!-- CLAIMS: C-001 -->
Use a translation-invariant Euclidean lattice of spacing $h>0$ in four dimensions. Its momentum domain is the Brillouin zone $\mathcal B_h=[-\pi/h,\pi/h]^4$. For $K\in\mathcal B_h$ put $\widehat K_\mu=2\sin(hK_\mu/2)/h$ for each coordinate, and write $\widehat{\mathbf K}$ for the three spatial components. The reference pair covariances are $C_j(K)=D_j(|\widehat K|^2)/N$, with $j=\sigma,\pi$ for amplitude and phase, $N>0$ the component count, and $D_j(s)=\int_{[0,\infty)}d\mu_j(\nu)/(s+\nu)$. The positive spectral measure $\mu_j$ has finite nonzero mass $S_j$. Let $\tau\ge 0$ be the spatial heat time, $\gamma\ge0$ the quartic strength, $\rho=\max(h^2,\tau)$, and $H(x)=e^{-x}-1+x$. We solve a Hartree approximation, meaning that a pair of fields in the quartic is contracted with the unknown Gaussian covariance. The fermion mass entering the reference spectrum is fixed (DS-B97i, DS-B97m).

<!-- CLAIMS: C-002 -->
Write $j'$ for the other pair mode and $b_j(w)=12w_j+4w_{j'}$. The equations for the matched covariance $G_j$ and scaled variance $w_j$ are
$$
G_j(K)=\left[C_j(K)^{-1}+\frac{\gamma}{\rho} b_j(w)H(2\tau|\widehat{\mathbf K}|^2)\right]^{-1},
\qquad
w_j=\rho\int_{\mathcal B_h}\frac{d^4K}{(2\pi)^4} e^{-2\tau|\widehat{\mathbf K}|^2}G_j(K).
$$
The constant and linear coefficients of $H$ at zero vanish, which fixes the constant and spatial slope in the inverse covariance relative to the reference at each cutoff. A massless reference pole at $K=0$ is treated by the almost-everywhere covariance or as a distribution. When $\tau=0$, the inverse correction is zero identically and the finite-lattice integral still defines $w$ (DS-B97m).

## Uniform existence bound

<!-- CLAIMS: C-003 -->
Set $p=\sqrt{\rho}\,K$, $\ell=h/\sqrt{\rho}$, and $a=\tau/\rho$. Then $\max(\ell^2,a)=1$. Define $q_{\ell,\mu}=2\sin(\ell p_\mu/2)/\ell$ on $\mathcal B_\ell=[-\pi/\ell,\pi/\ell]^4$, with $q_{0,\mu}=p_\mu$ and $\mathcal B_0=\mathbb R^4$. The scaled integral map for $w$ has denominator $\rho N/D_j(|q_\ell|^2/\rho)+\gamma b_j(w)H(2a|\mathbf q_\ell|^2)$ and numerator $e^{-2a|\mathbf q_\ell|^2}$. The reference bound $D_j(s)\le S_j/s$ gives $\rho N/D_j(|q_\ell|^2/\rho)\ge(N/S_j)|q_\ell|^2$. Put $k=4/\pi^2$. The sine bound on its half-period gives $k|p|^2\le |q_\ell|^2\le |p|^2$. Since $H$ is nonnegative and increasing, the integral map has a uniform rectangular range: use the majorant $(S_j/(Nk))|p|^{-2}$ on the cube $[-\pi,\pi]^4$ when $\ell=1$, and its product with $e^{-2k|\mathbf p|^2}$ on all of $\mathbb R^4$ when $a=1$. Both bounds are integrable on their respective domains (DS-B97m).

<!-- CLAIMS: C-004 -->
For $a>0$ the row-sum bound on the derivative of this map is
$$
\begin{aligned}
\frac{16\gamma(S_j/N)^2}{k^2}
\int_{\mathbb R^4}\frac{d^4p}{(2\pi)^4}
 \frac{e^{-2ak|\mathbf p|^2}H(2a|\mathbf p|^2)}{|p|^4}
=\frac{\gamma(S_j/N)^2}{\pi^2 k^2}
 \left[\frac1k-\log(1+1/k)\right].
\end{aligned}
$$
For the equality integrate $p_4$ first and then use $x=2a|\mathbf p|^2$ in the spatial radial integral. The result uses $\int_0^\infty e^{-kx}H(x)\,dx/x=1/k-\log(1+1/k)$. At $a=0$ the derivative is zero. If the maximum displayed bound over $j$ is less than one, the map is a contraction in the supremum norm on its rectangular range and its fixed point is unique. The estimate is independent of $h$ and $\tau$ (DS-B97m).

## Joint removal at fixed momentum

<!-- CLAIMS: C-005 -->
Along any joint limit with $\ell\to\ell_*$ and $a\to a_*$, the scaled variance converges to the fixed point of the same integral map with $\mathcal B_{\ell_*}$, $q_{\ell_*}$, and $a_*$, replacing the reference inverse in the denominator by $(N/S_j)|q_{\ell_*}|^2$. The spectral limit follows from $sD_j(s)\to S_j$ by dominated convergence in $\mu_j$. The union of the two integrable majorants provides dominated convergence for the maps at the limiting fixed point. The distance between the two fixed points is bounded by the map difference there divided by one minus the common contraction bound. In particular the numerical ultraviolet variance limits can depend on the path (DS-B97m).

<!-- CLAIMS: C-006 -->
At fixed nonzero $K$ the unscaled inverse correction is bounded by a constant times $(\tau^2/\rho)|\mathbf K|^4$, since $H(x)\le x^2/2$ and $w$ is bounded. This tends to zero on every joint path, including zero spatial heat throughout. The covariances approach $D_j(|K|^2)/N$ at nonzero $K$ and in local $L^p$ for $1\le p<2$, using $G_j\le C_j\le S_j/(Nk|K|^2)$ on the momentum domain. This convergence also covers paths along which $\ell$ or $a$ fails to converge. The result removes both cutoffs for these fixed-momentum pair covariances. It leaves the fermion, screening, and transverse vertex equations with dynamical feedback open (DS-B97m).

## Numerical limits

<!-- CLAIMS: C-007 -->
For the limiting map put $d_j=N/S_j$ and $u=|\mathbf q_\ell|^2+\gamma b_j(w)H(2a|\mathbf q_\ell|^2)/d_j$. The normalized temporal integral of $[d_j(q_{\ell,4}^2+u)]^{-1}$ is $1/[d_j\sqrt{u(4+\ell^2u)}]$, including $\ell=0$ by continuity. At $N=3$, $S_\sigma\simeq69.39929248$, $S_\pi\simeq103.65838704$, and $\gamma=0.001$, the uniform contraction bound is about $0.901417648$. For $(\ell_*,a_*)=(1,0)$, where the lattice refinement uses zero heat, the limiting variance pair is approximately $(3.584089221,5.353381777)$. For $(\ell_*,a_*)=(0,1)$, where the heat length exceeds the mesh length asymptotically, it is approximately $(0.143915725,0.212047154)$. These are ultraviolet scaled variances of the same closure. Both paths yield the same fixed-momentum covariance limit (DS-B97m).
