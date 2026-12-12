# Local pair counterterms in the zero-spatial-heat response limit

## Which response is varied

<!-- CLAIMS: C-001 -->
Use the flat Euclidean pair sector with fixed homogeneous orientation and radius $m>0$. At zero quartic coupling the two boson covariances are $C_j(K)=D_j(K^2)/N$, where $j=\sigma,\pi$ denotes amplitude or phase, $K=(\mathbf K,K_4)$, $N$ is fixed, and $D_j(s)=\int d\mu_j(\nu)/(s+\nu)$ uses a positive spectral measure $\mu_j$ of finite total weight $S_j=\int d\mu_j$. The amplitude threshold is positive and the phase measure may contain a massless atom. The derivative in this calculation is the first response to the spatially smoothed quartic at zero quartic coupling. The corresponding finite-volume Gaussian moment formulas have an infinite-volume coefficient at every positive spatial heat time $\tau$. This construction does not take the thermodynamic limit of the full interacting measure (DS-B98u, DS-B98w, DS-B97d).

<!-- CLAIMS: C-002 -->
Write $v_j(\tau)$ for the spatially smoothed Gaussian variance in infinite volume and $r=|\mathbf K|$ for spatial transfer. The first derivative of the inverse pair covariance is $b_j(\tau)e^{-2\tau r^2}$, where $b_j=12v_j+4v_{j'}$ and $j'$ is the other channel. Integrating temporal momentum and changing the spatial radial variable to $x=\sqrt{2\tau}|\mathbf p|$ gives
$$
\tau v_j(\tau)=\frac1{8\pi^2N}\int_0^\infty
 x^2 e^{-x^2}\int\frac{d\mu_j(\nu)}{\sqrt{x^2+2\tau\nu}}\,dx .
$$

<!-- CLAIMS: C-003 -->
The bound on the bracket is $S_j/x$. Pointwise convergence and dominated convergence therefore give $\tau v_j(\tau)\to S_j/(16\pi^2N)$. Define $\beta_j(\tau)=\tau b_j(\tau)$ and
$$
\beta_j^*=\frac{12S_j+4S_{j'}}{16\pi^2N}.
$$

<!-- CLAIMS: C-004 -->
Then $0<\beta_j(\tau)\le\beta_j^*$ and $\beta_j(\tau)\to\beta_j^*$. The Gaussian site moment controls the divergence of the inverse response before matching (DS-B98u, DS-B97d).

## Two local conditions and their consequences

<!-- CLAIMS: C-005 -->
Subtract the constant inverse shift $b_j(\tau)$ by a quadratic counterterm. The constant-matched first inverse response is
$$
K^{(0)}_{j,\tau}(r)=\beta_j(\tau)\frac{e^{-2\tau r^2}-1}{\tau}
\ \longrightarrow\ -2\beta_j^*r^2 .
$$

<!-- CLAIMS: C-006 -->
The finite limit depends on spatial momentum only. It is an anisotropic kinetic shift, so constant matching alone leaves a regulator-selected spatial term. If the matching also prescribes zero change of the spatial slope at $r^2=0$, add the spatial kinetic counterterm $2\beta_j(\tau)r^2$. The twice-matched response is
$$
K^{(1)}_{j,\tau}(r)=\beta_j(\tau)\frac{e^{-2\tau r^2}-1+2\tau r^2}{\tau}
\ \longrightarrow\ 0 .
$$

<!-- CLAIMS: C-007 -->
The two counterterm coefficients are fixed uniquely among a constant and a term linear in $r^2$ by the two zero-transfer conditions. These conditions apply to the extended momentum formula at the origin, including when the exact zero spatial mode is omitted from the model. At fixed selected mean the terms can be implemented as quadratic forms in the radial and perpendicular fluctuations, with their frame axes rotated along with the selected mean. The matching is perturbative, for the derivative at zero quartic coupling (DS-B97d).

<!-- CLAIMS: C-008 -->
For both schemes $|K^{(i)}_{j,\tau}(r)|\le2\beta_j^*r^2$, by the bounds on $1-e^{-x}$ and $e^{-x}-1+x$ for $x\ge0$. The corresponding derivative of the **covariance** is $-\big[D_j(K^2)/N\big]^2 K^{(i)}_{j,\tau}(|\mathbf K|)$. At $K\ne0$ its absolute value is bounded uniformly in $\tau$ by $2\beta_j^*S_j^2/(N^2 K^2)$. This controls the zero-heat limit at every fixed nonzero four-transfer and provides a common bound for exchange integrals with the zero-momentum Taylor subtractions. In the massive fermion inverse and vertex those subtracted kernels are bounded near zero and of order $|K|^{-3}$ at infinity. The four-dimensional product with the stated covariance bound is integrable. The raw local square is a different object from this matched two-point derivative. A perturbative counterterm for the latter does not establish existence of the former, or of a positive zero-heat interacting measure (DS-B97c, DS-B97d).

## Numerical replay

<!-- CLAIMS: C-009 -->
In the reference $m=0.5$, $N=3$, write $\ell=\log(\nu/(4m^2))$, $\beta=\sqrt{1-e^{-\ell}}$, $R_0=(-2+\beta[\ell+2\log(1+\beta)])/(8\pi^2)$, $R_\sigma=.02-.05e^{-\ell}-\beta^2R_0$, $R_\pi=.02-R_0$, $I_\sigma=\beta^3/(8\pi)$, and $I_\pi=\beta/(8\pi)$. The measures have continuous densities $I_j/[\pi(R_j^2+I_j^2)]$ in $d\ell$ and the phase additionally has weight $50$ at zero mass. The two limits $\beta_j^*$ are approximately $2.633137153699$ and $3.211665822160$. At $r^2=4$ the constant-matched limiting inverse shifts are about $-21.065097229588$ and $-25.693326577276$. The programs also evaluate finite positive heat times and verify that the additional kinetic condition drives these shifts to zero (DS-B99q, DS-B97d).
