# Removing the additional modulus terms from the correlated SL2 phase

## Pure phase and its continuum limit

<!-- CLAIMS: C-001 -->
On the unit four-torus use the coframe $E=\left(\begin{smallmatrix}e^l&u^\mathsf T T\\0&T\end{smallmatrix}\right)$, where $u=z/\sqrt{1+|z|^2}$, $z\in\mathbb R^3$, and $T$ is upper triangular with positive diagonal. With frame metric $\eta=\operatorname{diag}(1,-1,-1,-1)$ the time column is timelike and $T^\mathsf T(I-uu^\mathsf T)T$ is the positive matrix giving the negative spatial metric. The real coordinates of $E$ are $l,z$, the logarithms of the diagonal entries of $T$, and its off-diagonal entries. The four traceless spin connection matrices have coordinates in the six real generators $\sigma_i,i\sigma_i$, with $\sigma_i$ the Pauli matrices. Use independent centered real Gaussian Fourier series for all these real coordinates, with coefficient variance $(1+4\pi^2|k|^2)^{-8}$ at $k\in\mathbb Z^4$ in a real orthonormal basis. Their almost sure absolute convergence with two derivatives follows by summing expected coefficient magnitudes. Denote the Gaussian reference expectation by $\mathbb E_0$ (DS-G99a, DS-G99c).

<!-- CLAIMS: C-002 -->
Write $v=\det E$, $V=\int v\,d^4x$, and $F_{\mu\nu}=\partial_\mu A_\nu-\partial_\nu A_\mu+[A_\mu,A_\nu]$. Let $F_{ab}=\sum_{\mu,\nu}(E^{-1})^\mu{}_a(E^{-1})^\nu{}_b F_{\mu\nu}$. For a traceless spin matrix $f$, $L(f)$ is the Lorentz matrix of $X\mapsto fX+Xf^\dagger$ in the Hermitian basis $I,\sigma_1,\sigma_2,\sigma_3$. Set
$$
\mathcal R=\int v\sum_{a,b,c}L(F_{ab})^a{}_c\eta^{cb}\,d^4x,\quad
\mathcal I=\int v\sum_{a<b}\operatorname{tr}(F_{ab}^\dagger F_{ab})\,d^4x.
$$
Use $\mathcal I$ only as a nonnegative bound, not as an interaction in the weight. The phase is $W=\exp[i\alpha\mathcal R-i\xi V]$ at real $\alpha,\xi$ and its normalizer is $Z=\mathbb E_0 W$. This removes the additional positive weights proportional to curvature norm and volume (DS-G99b, DS-G99c).

<!-- CLAIMS: C-003 -->
For the approximating laws truncate all four Fourier indices and use the grid sum of the phase at spacing $h$. On each edge use transport from the truncated connection, defined by $\dot U=-A_\mu\dot x^\mu U$. Replace each curvature by $-(P-P^{-1})/(2h^2)$, where $P$ is the transport around the corresponding forward-oriented coordinate square. The second-order transport expansion yields uniform convergence of the grid curvature to $F$ along any joint cutoff removal. The coframe and its inverse converge uniformly, so the sampled curvature and volume integrals converge almost surely. For real phase coefficients the full complex weights have modulus one. At $Z\ne0$ their normalized densities converge in $L^1$ on the common reference space and their total variation norms converge to $1/|Z|$. Traces of fixed closed-path transports converge under the common reference from uniform convergence of the connection. The complex trace marginals are tight in absolute variation by domination by the reference and the nonzero normalizer. The same conclusion holds along the joint limit with any two additional nonnegative coefficients of $\mathcal I,V$ tending to zero, by the same bounded-weight argument. The Gaussian covariance remains part of the model (DS-G99a, DS-G99b, DS-G99c).

## An explicit nonzero region

<!-- CLAIMS: C-004 -->
Let $v_0=\sum_{k\in\mathbb Z^4}(1+4\pi^2|k|^2)^{-8}$ be the pointwise variance of a real coordinate, and $d_0$ the same sum with numerator $4\pi^2k_1^2$, the variance of one coordinate derivative. By volume one and the Gaussian exponential moment, $\mathbb E_0 V=\exp(2v_0)$ since $\log v$ at each point is the sum of four independent Gaussian coordinates. For the connection at a fixed point, derivative fields have zero covariance with the undifferentiated fields and derivatives of distinct coordinate directions have zero covariance. The Gaussian reference and its independence across $A_\mu$ consequently give zero cross second moments of curvature matrices in different coordinate planes. In each plane
$$
C_F:=\mathbb E_0\|F_{\mu\nu}\|_F^2=24d_0+192v_0^2 .
$$
The linear derivative has variance $2d_0$ for each of six real coefficients and the squared Frobenius norm contributes a factor two. In the quadratic commutator the two independent complex Pauli coefficient vectors have $\mathbb E|a_j|^2=2v_0$. The commutator has coefficient vector $2i(a\times b)$, and each squared cross-product component has mean $8v_0^2$. Products between a linear derivative and a quadratic commutator have zero expectation by Gaussian parity. The mean scalar curvature itself vanishes since each curvature matrix has mean zero independently of the coframe (DS-G99c).

<!-- CLAIMS: C-005 -->
Independence of geometry and connection under the reference gives $\mathbb E_0\mathcal I=C_F\mathbb E_0[v\|\wedge^2E^{-1}\|_F^2]$, where $\wedge^2$ denotes the induced matrix on alternating two-vectors. In four dimensions the complementary-minor identity gives $v\|\wedge^2E^{-1}\|_F^2=v^{-1}\|\wedge^2E\|_F^2$. The sum of products of pairs of squared singular values is at most $3\|E\|_F^4/8$. Since $|u|<1$, $\|E\|_F^2$ is bounded by $e^{2l}+2\sum_{i\le j}T_{ij}^2$. For its squared expectation weighted by $v^{-1}$, completing the square shifts each of the four log coordinates by $-v_0$ and gives the overall multiplier $\exp(2v_0)$. The sum of weighted exponential terms has tilted mean $7$ and second moment $36+13e^{4v_0}$, from weights $(1,2,2,2)$. The independent off-diagonal contribution is twice the sum of three squared real Gaussian variables, of mean $6v_0$ and second moment $60v_0^2$. This yields the bound (DS-G99c)
$$
B_{\mathcal I}:=\frac38 C_F e^{2v_0}\left(36+13e^{4v_0}+84v_0+60v_0^2\right)
\ \ge\ \mathbb E_0\mathcal I .
$$

<!-- CLAIMS: C-006 -->
The pointwise Einstein–Cartan contraction and Cauchy–Schwarz give $|\mathcal R|\le4\sqrt3\sqrt{V\mathcal I}$. Therefore
$$
|Z-1|\le 4\sqrt3\sqrt{e^{2v_0}B_{\mathcal I}}|\alpha|+e^{2v_0}|\xi|.
$$
The bounds on $v_0,d_0$ follow by summing a Fourier cube and bounding tails. A shell $\max_i|k_i|=m$ has $64m^3+16m$ labels. With $a=4\pi^2$ the tails at cube radius $M\ge1$ are bounded by $80a^{-8}M^{-12}/12$ and $8a^{-7}M^{-10}$ respectively. The resulting volume factor is below $7.390$ and the scalar factor is below $15000$. In particular $15000|\alpha|+7.390|\xi|<1$ ensures a nonzero normalizer with the additional modulus coefficients set to zero. The two nonzero Fourier sums are approximately $v_0-1=1.125176923\times10^{-12}$ and $d_0=1.126530098\times10^{-11}$. This explicit region concerns the chosen covariance and spin-coordinate normalization (DS-G99c).
