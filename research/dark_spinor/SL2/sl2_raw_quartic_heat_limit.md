# What the unrenormalized quartic does when both cutoffs are removed

## A positive interaction over the matched Gaussian

<!-- CLAIMS: C-001 -->
Take the periodic four-dimensional torus of side $2\pi$ and volume $\mathcal V=(2\pi)^4$. The lattice spacing is $h=2\pi/n$ for odd $n$. For channel $j=\sigma,\pi$, the Gaussian covariance at lattice squared momentum $s$ is $D_j(s)/N$, with fixed component count $N$, $D_j(s)=\int d\mu_j(\nu)/(s+\nu)$ for a positive measure on $[0,\infty)$, and finite spectral weight $S_j=\int d\mu_j\in(0,\infty)$. Omit the spatially constant sector and use an orthonormal Fourier basis. Apply spatial heat time $\tau\ge0$ to the two independent real fluctuations to obtain $Y_\sigma,Y_\pi$. The mode multiplier is $e^{-\tau\lambda_{h,\mathrm{sp}}}$, where the spatial symbol is the spatial part of $\lambda_h(p)=4h^{-2}\sum_\alpha\sin^2(hp_\alpha/2)$. On the lattice define $A=h^4\sum_x(Y_\sigma(x)^2+Y_\pi(x)^2)^2$, the positive quartic energy before any counterterms. The normalized interacting law at coupling $\gamma\ge0$ uses the density $e^{-\gamma A}/Z$, $Z=\mathbb E_0e^{-\gamma A}$ (DS-B98t, DS-B97c, DS-B97h).

## Its size and concentration

<!-- CLAIMS: C-002 -->
Let $R=\min(h^{-1},\tau^{-1/2})$, with the heat term interpreted as infinite when $\tau=0$. Write $v_j=\mathbb E_0Y_j(x)^2$. For each component, $v_j$ is bounded above and below by positive constants times $R^2$ for large $R$. For the lower bound use a four-dimensional shell with temporal and spatial coordinates of size proportional to $R$ and small enough to lie inside the retained mesh. It has order $R^4$ modes, each covariance is of order $R^{-2}$ because $sD_j(s)\to S_j$, and the heat factors have a positive uniform lower bound. For the upper bound in the mesh-dominated case sum $|p|^{-2}$ up to a constant times $h^{-1}$. In the heat-dominated case first sum the temporal inverse denominator by $\sum_{p_4}(p_4^2+|\mathbf p|^2)^{-1}\le C/|\mathbf p|$ and then sum the exponentially weighted spatial modes. These estimates use the global sine lower bound on the lattice symbol (DS-B97h).

<!-- CLAIMS: C-003 -->
The Gaussian moment identity is $\mathbb E_0 A=\mathcal V(3v_\sigma^2+2v_\sigma v_\pi+3v_\pi^2)$. To bound the connected energy covariance, expand each even quartic monomial in its Gaussian normal products. A normal product subtracts all contractions within a single site. In the quartic covariance at two sites, nonzero terms have two or four cross-contractions between the sites. In absolute value the result is bounded by a constant times $(v_\sigma+v_\pi)^2\sum_j C_{j,\tau}(x-y)^2$, where $C_{j,\tau}$ is the heat-smoothed site covariance. Terms with four cross-contractions satisfy the same bound since $|C_{j,\tau}|\le v_j$. Parseval on the finite lattice and the positive spectral estimate bound the volume-weighted sum $h^4\sum_z C_{j,\tau}(z)^2$ by $O(1+\log R)$. In the heat-dominated case the temporal sum of the squared denominator is at most $C/|\mathbf p|^3$ and the spatial heat factor gives the logarithm. In the mesh-dominated case the four-dimensional sum of $|p|^{-4}$ gives it directly. Therefore
$$
\mathbb E_0 A\asymp R^4,\qquad
\operatorname{Var}_0(A)=O(R^4(1+\log R)),
\qquad
\frac{A-\mathbb E_0A}{R^4}\longrightarrow0
\quad\text{in mean square}.
$$

<!-- CLAIMS: C-004 -->
Thus the bare energy diverges with high probability whenever both the spacing and heat time are removed (DS-B97h).

## What happens to the normalized weight

<!-- CLAIMS: C-005 -->
If $\gamma R^4\to\infty$, then $\gamma A\to\infty$ in probability and $Z\to0$ by boundedness of the Boltzmann factor. This includes every fixed positive coupling. It means the previous positive lower bound on normalization for fixed heat time cannot be used in this limit. It does not decide whether a differently analyzed or renormalized probability law can converge (DS-B97h).

<!-- CLAIMS: C-006 -->
If $\gamma R^4$ stays bounded, the fluctuation term $\gamma(A-\mathbb E_0A)$ tends to zero in first mean. On the nonnegative axis the exponential $e^{-x}$ is Lipschitz with constant one. Hence $e^{-\gamma A}$ differs in first mean from the deterministic factor $e^{-\gamma\mathbb E_0 A}$ by a quantity tending to zero. That deterministic factor stays bounded below because $\mathbb E_0 A=O(R^4)$. After normalization the density therefore tends to one in first mean, so the normalized weak-coupling law approaches the Gaussian in total variation along this range of scales (DS-B97h).

## Path-dependent mean coefficients

<!-- CLAIMS: C-007 -->
If $\tau/h^2\to c<\infty$, rescale lattice momentum by $h$ and integrate the temporal Brillouin angle. The limit of $h^2 v_j$ is $(S_j/N) I(c)$ with
$$
I(c)=\int_{[-\pi,\pi]^3}\frac{d^3\theta}{(2\pi)^3}
 \frac{e^{-2cL_{\rm sp}(\theta)}}{\sqrt{L_{\rm sp}(\theta)(L_{\rm sp}(\theta)+4)}},
\qquad
L_{\rm sp}(\theta)=4\sum_{\alpha=1}^3\sin^2(\theta_\alpha/2).
$$

<!-- CLAIMS: C-008 -->
Indeed $h^2 v_j$ is a Riemann sum for the scaled covariance. Away from zero its symbol tends to the fixed spectral weight divided by the full lattice symbol. The near-zero sum is bounded by the integral of the inverse squared radius and tends uniformly to zero as the omitted ball shrinks. Integrating the temporal angle then uses the average of $(A+4\sin^2(t/2))^{-1}$, which is $[A(A+4)]^{-1/2}$ for $A>0$. In the heat-dominated regime $\tau/h^2\to\infty$, rescaling momenta by $\sqrt{\tau}$ instead gives $\tau v_j\to S_j/(16\pi^2 N)$. On compact rescaled momentum sets the sine factors tend to their continuum values. For the tail one uses the spatial exponential and the summable temporal inverse square. The near-origin rescaled bound is again the locally integrable inverse squared radius (DS-B97d, DS-B97h).

## Numerical checks

<!-- CLAIMS: C-009 -->
For $m=0.5$, $N=3$, the spectral continuous densities in $\ell=\log(\nu/(4m^2))$ are $I_j/[\pi(R_j^2+I_j^2)]$ with $\beta=\sqrt{1-e^{-\ell}}$, $R_0=(-2+\beta[\ell+2\log(1+\beta)])/(8\pi^2)$, $(R_\sigma,R_\pi)=(.02-.05e^{-\ell}-\beta^2R_0,.02-R_0)$ and $(I_\sigma,I_\pi)=(\beta^3,\beta)/(8\pi)$. The phase massless atom has weight fifty. The numerical Brillouin integrals $I(0),I(1)$ are approximately $0.15493339$ and $0.00641436$. The heat-dominated limit of $\tau^2\mathbb E_0 A$ is approximately $424.10838$. These benchmarks use the raw positive quartic. They do not include the separate local matching terms used for fixed-order response (DS-B99q, DS-B97d, DS-B97h).
