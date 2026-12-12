# All-transfer pair response of the spatially smoothed quartic

## Covariance and response convention

<!-- CLAIMS: C-001 -->
Use the fixed-mean scalar pair law on a four-torus of side $2\pi$. The amplitude and phase coordinates are independent in the Gaussian reference. Their unperturbed covariances are $C_j(k)=D_j(k_0^2+|\mathbf k|^2)/N$, where $j=\sigma,\pi$ labels the amplitude and phase, $k_0$ is temporal momentum, $\mathbf k$ is spatial momentum, and $N$ is the component count. The spatially constant modes are excluded. Write $H$ for the spatial heat operator with multiplier $h(\mathbf k)=e^{-\tau|\mathbf k|^2}$ at fixed heat time $\tau>0$. Let $v_j$ be the variance of $(Hu)_j$ at a point under the Gaussian. The interacting law is proportional to $e^{-\gamma A}$ times the Gaussian law, with $A=\int[(Ha)^2+(Hb)^2]^2\,d^4x$ and positive coupling $\gamma$. Write $G_{j,\gamma}(k)$ for the interacting covariance. Its inverse is the inverse pair response (DS-B98t, DS-B98u).

## Exact first derivative at every retained transfer

<!-- CLAIMS: C-002 -->
Take a normalized real Fourier mode $X$ of component $j$ with variance $C_j(k)$. Differentiating the normalized expectation of $X^2$ at $\gamma=0$ gives $-\operatorname{Cov}_0(X^2,A)$. At each site let $Y=(Hu)_j$ and $Y'$ be the other smoothed component. The centered Gaussian moments give
$$
\operatorname{Cov}_0(X^2,Y^4)=12\,\operatorname{Cov}_0(X,Y)^2v_j,\qquad
\operatorname{Cov}_0(X^2,2Y^2Y'^2)=4\,\operatorname{Cov}_0(X,Y)^2v_{j'} .
$$

<!-- CLAIMS: C-003 -->
The other pure fourth power is independent of $X$. These formulas follow by pairing the two occurrences of $X$ with the site variables. For $Y^4$ the number of ways is $4\cdot3$, and for $Y^2$ it is $2$ together with the coefficient two multiplying the mixed monomial. The covariance $\operatorname{Cov}_0(X,Y)$ is $C_j(k)h(\mathbf k)$ times the normalized real Fourier basis function. Its spatial and temporal squared norm integrates to one. Therefore
$$
\left.\partial_\gamma G_{j,\gamma}(k)\right|_{0^+}
 =-C_j(k)^2 h(\mathbf k)^2(12v_j+4v_{j'}),\qquad
\left.\partial_\gamma G_{j,\gamma}(k)^{-1}\right|_{0^+}
 =h(\mathbf k)^2(12v_j+4v_{j'}).
$$

<!-- CLAIMS: C-004 -->
Translation symmetry and independent sign reversals of the two components imply diagonal covariance in Fourier space and no mixed component covariance. The result concerns the right derivative at zero coupling. The same calculation holds on the finite lattice using its Fourier modes and the lattice heat multiplier (DS-B98u).

## Uniform control of the first approximation

<!-- CLAIMS: C-005 -->
For $\gamma\ge0$, the error after expanding the factor $e^{-\gamma A}$ through first order lies between zero and $\gamma^2 A^2/2$. The normalized Fourier mode satisfies $\mathbb E_0 X^4=3C_j(k)^2$. Thus Cauchy–Schwarz gives $\mathbb E_0[X^2 A^2]\le C_j(k)\sqrt{3\mathbb E_0 A^4}$. The moment $\mathbb E_0 A^4$ is uniformly bounded across the lattice refinements at fixed $\tau$ and volume. Indeed Jensen's inequality for the space-time average bounds it by the volume factor $\mathcal V^4$ times a uniform sixteenth Gaussian moment of the smoothed site fields. Their covariances are uniformly bounded by the spatial heat estimate. Jensen's lower bound on the normalizer is also uniform for $\gamma$ in a fixed bounded positive interval (DS-B98t, DS-B98u).

<!-- CLAIMS: C-006 -->
It follows that $G_{j,\gamma}(k)/C_j(k)$ admits the displayed first derivative divided by $C_j(k)$ with an error bounded by a constant times $\gamma^2$, uniformly in allowed transfer and mesh as $\gamma$ tends to zero. Since $C_j(k)$ is bounded uniformly on the sector $\mathbf k\ne0$, the corresponding inverse expansion is uniform after multiplying by $C_j(k)$, for sufficiently small $\gamma$. Explicitly the expansions are $G_{j,\gamma}/C_j=1-\gamma C_j h^2(12v_j+4v_{j\prime})+O(\gamma^2)$ and $C_jG_{j,\gamma}^{-1}=1+\gamma C_j h^2(12v_j+4v_{j\prime})+O(\gamma^2)$. At fixed spatial momentum the first inverse correction is independent of temporal momentum. At large spatial momentum it is exponentially suppressed. This gives a controlled response calculation in the interacting pair law with the chosen heat operator (DS-B98u).

## Numerical check

<!-- CLAIMS: C-007 -->
For the reference $\tau=0.25$, $N=3$, and $m=0.5$, the smoothed variances are $v_\sigma\simeq0.159491276989$ and $v_\pi\simeq0.423084922378$. At $|\mathbf k|^2=1$, the inverse slopes are approximately $2.187292101746$ and $3.466313122816$ for both $k_0=0$ and $k_0=2$. At $|\mathbf k|^2=4$ the two inverse slopes are approximately $0.488050836954$ and $0.773439002219$. These values refer to the auxiliary pair response. The fermion inverse and off-shell vector vertex require insertion of the changed pair covariance into the corresponding exchange equations, with the vector and gauge sectors also specified (DS-B98t, DS-B98u).
