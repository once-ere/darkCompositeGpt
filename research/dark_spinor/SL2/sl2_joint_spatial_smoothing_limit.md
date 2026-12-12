# Simultaneous removal of the mesh and spatial heat time

## The Gaussian square on the refining torus

<!-- CLAIMS: C-001 -->
Use a periodic four-dimensional torus of side $2\pi$ and volume $\mathcal V=(2\pi)^4$. The mesh size is an odd integer $n$, the spacing is $h=2\pi/n$, and the retained Fourier modes are the integer four-vectors with components between $-(n-1)/2$ and $(n-1)/2$. Use the flat Gaussian radial amplitude covariance $D(s)/N$ at fixed component count $N$, where $D(s)=\int d\mu(\nu)/(s+\nu)$, the positive spectral measure has threshold $4m^2>0$, and $S=\int d\mu>0$ is finite. The spatially constant fluctuations are omitted. The lattice squared momentum is $\lambda_h(p)=4h^{-2}\sum_{\alpha=1}^4\sin^2(hp_\alpha/2)$, with the sum restricted to the three spatial directions for $\lambda_{h,\mathrm{sp}}$ (DS-B99q, DS-B98t, DS-B97c).

<!-- CLAIMS: C-002 -->
Apply to the two amplitude inputs the spatial product multiplier
$$
w_{\tau,h}(p,r)=
1-(1-e^{-\tau\lambda_{h,\mathrm{sp}}(p)})(1-e^{-\tau\lambda_{h,\mathrm{sp}}(r)}).
$$

<!-- CLAIMS: C-003 -->
Here $\tau\ge0$ is a heat time. Form the product after trigonometric extension of the two input lattice fields. This prescription uses the actual sum of the two momenta and imposes a cutoff on both inputs. It does not alias their sum modulo $n$. For a Fourier probe of fixed momentum $Q\in\mathbb Z^4$ with unit norm, the variance of the centered quadratic amplitude term is
$$
V_{h,\tau}(Q)=\frac{2}{N^2\mathcal V}\sum_{p+r=Q}
   D(\lambda_h(p))D(\lambda_h(r))\,w_{\tau,h}(p,r)^2,
$$
where both modes must be retained and have nonzero spatial part. For a complex Fourier coefficient the variance is its mean squared modulus. For $Q\ne0$ translation invariance gives the same variance for the normalized real cosine probe. The product retains the constant-input multiplier one, hence also retains the linear term of the full pair composite (DS-B98n, DS-B98y, DS-B97c).

## The joint logarithm

<!-- CLAIMS: C-004 -->
Let $R=\min(h^{-1},\tau^{-1/2})$, taking $\tau^{-1/2}=\infty$ at $\tau=0$. At fixed $Q$ and on the shell $M<|p|<\eta R$, with $M$ larger than the probe and $\eta>0$ small, both inputs are inside the lattice domain. There, $\lambda_h(p)/|p|^2=1+O(\eta^2)$ and the same holds for $r=Q-p$ for sufficiently small $h$. The heat product is $1+O(\eta^4)$. The spectral limit $sD(s)\to S$ bounds the relative error uniformly when $M$ is large. Also $|Q-p|/|p|\to1$ uniformly over directions. The removed spatially constant input lines contribute only a bounded sum. Comparison of unit cubes with the radial integral gives $\sum_{M<|p|<\eta R}|p|^{-4}=2\pi^2\log R+O_{M,\eta}(1)$ in four dimensions, since the error on a cube is bounded by a constant times $|p|^{-5}$ (DS-B97c).

<!-- CLAIMS: C-005 -->
The tail beyond $\eta R$ is bounded independently of the two cutoffs for fixed $\eta,Q$. If $R=h^{-1}$, all allowed momenta lie within a constant times $R$, so the tail is a bounded ratio of radii in the four-dimensional harmonic sum. If $R=\tau^{-1/2}$, first remove the bounded-ratio annulus through $2R$. Outside it, the region $|\mathbf p|\le R$ has $|p_4|\gtrsim R$ and $O(R^3)$ spatial modes. Summing $p_4^{-4}$ above $R$ gives $O(R^{-3})$. In the region $|\mathbf p|>R$ the multiplier is bounded by a constant times $e^{-c\tau|\mathbf p|^2}$ for a positive constant $c$, because the other input differs from $-p$ by the fixed probe. The temporal sum of $(p_4^2+|\mathbf p|^2)^{-2}$ is bounded by a constant times $|\mathbf p|^{-3}$. The remaining three-dimensional radial sum is bounded by the integral of $e^{-c\tau u^2}\,du/u$ from $R$ to infinity. The estimates use the global sine bound $\lambda_h(p)\ge4|p|^2/\pi^2$ and the positive spectral bound $D(s)\le S/s$ (DS-B97c).

<!-- CLAIMS: C-006 -->
Taking the two cutoffs to their limits and then tightening the intermediate-shell errors yields
$$
\lim_{h\to0,\ \tau\to0}\frac{V_{h,\tau}(Q)}{\log(R/m)}
  =\frac{S^2}{4\pi^2N^2}
$$
at every fixed transfer under this Gaussian reference. The statement includes heat-dominated paths, mesh-dominated paths, and the raw lattice with $\tau=0$. The normalization comes from the factor two in the centered-square contraction, the side-$2\pi$ torus with orthonormal Fourier modes, and the four-dimensional sphere area (DS-B97c).

## Consequence for removing the smoothing

<!-- CLAIMS: C-007 -->
At a fixed real Fourier test, write the centered quadratic variable as a finite Gaussian quadratic sum. Its variance is twice the sum of squared eigenvalues. The eigenvalues have a uniform absolute bound because the Gaussian covariance is bounded by $D(0)/N$, the heat operators are contractions, and the test is bounded. The covariance-weighted test operator at cutoff is $C_h^{1/2}(H M_f+M_f H-HM_fH)C_h^{1/2}$, where $C_h$ is the Gaussian covariance and $M_f$ is multiplication by the real test. The logarithm of the characteristic modulus at any nonzero real argument $t$ is $-\tfrac14\sum_i\log(1+4t^2\lambda_i^2)$. The divergence of the squared eigenvalues forces this modulus to zero, regardless of any deterministic centering. Thus a probability-law limit for the unrescaled quadratic amplitude term fails along every simultaneous removal path for the prescribed Gaussian. A different interacting ultraviolet law or a changed definition of the composite lies outside this obstruction (DS-B98p, DS-B97c).

## Numerical refinement check

<!-- CLAIMS: C-008 -->
For $m=0.5$, $N=3$, take $\ell=\log[\nu/(4m^2)]$, $\beta=\sqrt{1-e^{-\ell}}$, $I=\beta^3/(8\pi)$, and $R_a=.02-.05e^{-\ell}-\beta^2[-2+\beta(\ell+2\log(1+\beta))]/(8\pi^2)$. The density in $d\ell$ is $I/[\pi(R_a^2+I^2)]$. The logarithmic coefficient is approximately $13.55525961$. At $Q=0$ on mesh $n=33$, the variances for $\tau=h,h^4,0$ are approximately $0.858449780013$, $15.028820219427$, and $15.632383960763$. These are finite-cutoff tests of the mode sum. The asymptotic coefficient follows from the controlled momentum shells instead of a fit to those values (DS-B99q, DS-B97c).
