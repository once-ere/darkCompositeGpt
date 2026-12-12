# Conductance fluctuations under the normalized spacelike geometry phase

## Joint geometry observables

<!-- CLAIMS: C-001 -->
Take the four-dimensional unit torus with $M=n^4$ sites and $h=1/n$. At each site use the Gaussian rescaled time-column-gauge coframe conditioned to have positive determinant and spacelike coordinate slice. Independently use all Haar-damped noncompact links in the same refinement regime: the damping scales $\delta_h,\epsilon_h$ tend to zero and $\kappa_h=\bar\kappa/(\delta_h\epsilon_h^4)$. For a site $x$, write $Y_x$ for its curvature contraction multiplied by $\epsilon_h^4$, $V_x$ for the scaled four-volume, and $\alpha_x$ for coordinate-three of the intrinsic positive slice Dirichlet coefficient $\sqrt{\det G_x}G_x^{-1}$. Here $G_x$ is the positive Lorentz pullback on the coordinate slice. The curvature field has conditional mean zero given the coframes, and the centered curvatures at distinct roots have zero covariance under the positive reference. All fixed curvature and volume moments are uniformly bounded. Denote the one-site means by $\overline V$ and $\overline\alpha$, and their relevant fluctuation variances by $\sigma_C^2$ and $\sigma_V^2$ for curvature and volume (DS-B97a, DS-B97b, DS-B97f, DS-B97g).

<!-- CLAIMS: C-002 -->
For smooth real test functions $f,g,b$ define
$$
C_h(f)=M^{-1/2}\sum_x f(x)Y_x,\qquad
V_h(g)=M^{-1/2}\sum_x g(x)(V_x-\overline V),\qquad
A_h(b)=\frac{\sum_x b(x)(\alpha_x-\overline\alpha)}{\sqrt M\log M}.
$$

<!-- CLAIMS: C-003 -->
The one-site conductance tail is $\mathbb P(\alpha_x>x)\sim C_\alpha\log(x)/x^2$ with $C_\alpha=12/(5\pi p_*)$ and $p_*=\tfrac12-\tfrac1\pi$. Thus the conductance fluctuation variance per squared test norm is $\sigma_\alpha^2=C_\alpha/4$. This uses the larger conductance normalization because its second moment is infinite (DS-B97f, DS-B97g).

## Joint fluctuation limit after including the links

<!-- CLAIMS: C-004 -->
The mixed conductance–volume site moment is finite. In the conditional triangular decomposition let $A=R_{11}R_{22}$, $Z=R_{33}$, $q$ be the squared time projection, and write $\alpha=(A/Z)B_\lambda$ with $B_\lambda=\sqrt\lambda(1-u)+u/\sqrt\lambda$, where $\lambda$ is the signed-slice eigenvalue and $u$ the squared third direction cosine. The positive scaled lapse is $s_*$. Then $V=s_* AZ\sqrt{1-q}$ and their product is $s_*A^2\sqrt{1-q}\,B_\lambda$. The inverse factor cancels. The lapse and area moments are finite and the conditional angular mean of $B_\lambda$ is integrable. The mixed covariance therefore vanishes in the joint limit after division by the conductance factor $\log M$. The conductance–curvature covariance is zero for bounded functions of the coframes before taking any limit, by the conditional curvature mean (DS-B97a, DS-B97f, DS-B97g).

<!-- CLAIMS: C-005 -->
For a direct joint central limit argument, truncate the conductance at $\sqrt M(\log M)^{3/4}$. The union bound on the removed large values is $O((\log M)^{-1/2})$ by the displayed tail. Centering by the true mean instead of the truncated mean changes the normalized sum by $O((\log M)^{-3/4})$. The truncated variance divided by $(\log M)^2$ still tends to $\sigma_\alpha^2$. Truncate the scaled curvature and the volume at absolute value $M^{1/8}$, recenter, and use their uniform higher moments to make the truncation differences vanish. The covariance changes involving the truncated curvature or volume also vanish by Cauchy–Schwarz and the bounded normalized truncated conductance variance (DS-B97b, DS-B97f, DS-B97g).

<!-- CLAIMS: C-006 -->
Tile the lattice by blocks with side $\lfloor(\log M)^{1/32}\rfloor$ in mesh units, discarding fixed-width separators and the leftover boundary sites of vanishing fraction. The separators are wider than the finite curvature dependency range. The total variance of the discarded terms tends to zero, since each normalized site term has variance $O(1/M)$ and the dependency degree is bounded. The block sums are independent. The largest absolute normalized truncated conductance block is $O((\log M)^{-1/8})$. The curvature and volume blocks are bounded by $O(M^{-3/8}(\log M)^{1/8})$. This gives the independent-block Lindeberg condition for any real linear combination of finitely many probes. The limiting curvature, volume and conductance families are independent centered Gaussians under the conditioned positive reference. Their within-family covariances are respectively $\sigma_C^2\int f_1 f_2$, $\sigma_V^2\int g_1g_2$ and $\sigma_\alpha^2\int b_1b_2$ (DS-B97b, DS-B97f, DS-B97g).

## Normalization by the oscillatory phase

<!-- CLAIMS: C-007 -->
Use the scaled curvature coupling $\bar\kappa>0$ and a centered cosmological phase with $h^2\zeta_h\to z$. The phase multiplies the reference by
$$
\exp[i c C_h(1)-i d_h V_h(1)],\qquad
c=1/(2\bar\kappa),\qquad d_h=h^2\zeta_h/\bar\kappa\to d=z/\bar\kappa .
$$

<!-- CLAIMS: C-008 -->
Normalizing by its expectation gives the complex geometry measure at each sufficiently fine mesh. Bounded continuous tests of the three observables pass to the Gaussian joint limit. Moving $d_h$ to $d$ is allowed by uniform second moments for the volume. The limiting denominator is $\exp[-(\sigma_C^2c^2+\sigma_V^2d^2)/2]$ and is nonzero (DS-B97b, DS-B97g).

<!-- CLAIMS: C-009 -->
Under the normalized complex measure the limiting characteristic factor for these probes is
$$
\exp\!\left[-\frac12\left\{
  \sigma_C^2(\|f+c\|_2^2-c^2)
 +\sigma_V^2(\|g-d\|_2^2-d^2)
 +\sigma_\alpha^2\|b\|_2^2\right\}\right].
$$

<!-- CLAIMS: C-010 -->
The norms are on the unit-volume torus and the constants denote constant functions. The conductance tests retain their centered Gaussian factor and decouple from the phase at this normalization. The curvature and volume tests describe a complex measure and need not have characteristic moduli bounded by one. This is a weak finite-dimensional limit for the stated smeared observables, with no claim of tightness of the raw coframe or link fields (DS-B97b, DS-B97g).

## Numerical cross check

<!-- CLAIMS: C-011 -->
The finite site moment $\mathbb E[V_x\alpha_x]$ is approximately $21.949577116626$ and the covariance approximately $-4.611574290709$. The three positive-reference variances are approximately $92863.83909693$, $31.96727930$, and $1.051163036330$, respectively. For $\bar\kappa=32$ and $z=0.5$, the constant probes $(f,g,b)=(0,0,1)$ and $(.003,.2,1)$ give limiting normalized characteristic factors approximately $0.591211464178$ and $0.002920766813$. Rust integrates in $\sqrt\lambda=\sin\theta$, while Wolfram integrates directly in the conditional projection variable and combines the Gaussian factors independently (DS-B97g).
