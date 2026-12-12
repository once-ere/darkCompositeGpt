# Spacelike-conditioned coframes and noncompact links under four-dimensional refinement

## Reference and scaling

<!-- CLAIMS: C-001 -->
Use the four-dimensional unit torus with periodic lattice spacing $h=1/n$, $n\ge4$. At each site the time-column gauge uses a coframe $E=\bigl(\begin{smallmatrix}s&\beta^{\mathsf T}\\0&B\end{smallmatrix}\bigr)$, with Lorentz-frame rows and coordinate columns, $s>0$ and $\det B>0$. The normalized positive one-site reference is proportional to $s^3e^{-\delta_h\|E\|^2/2}$ and is now conditioned on the actual coordinate slice being spacelike, $B^\mathsf T B-\beta\beta^\mathsf T>0$. Use independent conditioned coframes at each site. Every link is independently integrated with the normalized $\mathrm{SL}(2,\mathbb C)$ Haar-damped probability with weight $e^{-\epsilon_h\cosh r}$, where $r$ is the boost rapidity. The damping scales $\delta_h,\epsilon_h$ both tend to zero. Put $E_*=\sqrt{\delta_h}E$. The event used for conditioning is scale invariant with positive probability $p=\tfrac12-\tfrac1\pi$ at each site (DS-G98t, DS-B97a, DS-B97b).

<!-- CLAIMS: C-002 -->
For each coordinate face $\mu<\nu$ let $a_{\mu\nu}$ and $b_{\mu\nu}$ be the three-component tuples of the signed complementary coframe minors for the boost and rotation frame pairs respectively. Define $Y_x(E_*,U)$ as the sum at site $x$ of these minors contracted with the corresponding Lorentz plaquette components. Write $V_x=\det E_{*,x}$ for its dimensionless volume factor. With $\kappa_h=\bar\kappa/(\delta_h\epsilon_h^4)$, $\bar\kappa>0$, and $\zeta_h=\Lambda_h\epsilon_h^4/\delta_h$, the pure geometry phase is
$$
\frac{h^2}{2\bar\kappa}\sum_x\epsilon_h^4Y_x(E_*,U)
-\frac{\zeta_h h^4}{\bar\kappa}\sum_xV_x .
$$
Here $\Lambda_h$ is the cosmological coefficient. The geometric damping is normalized before insertion of the phase. This prescription integrates all components on the specified conditioned domain and all fine links (DS-G98t, DS-B97b).

## Conditioned minor and volume moments

<!-- CLAIMS: C-003 -->
For the scaled spatial columns write the thin Gaussian factorization $V=QR$, with Euclidean orthonormal frame $Q$, positive-diagonal triangular $R$ independent of it, and $q=|Q^\mathsf T e_0|^2$ for the unit time coordinate $e_0$. The slice condition is $q<1/2$. Its conditionally normalized density in $q$ is the $\operatorname{Beta}(3/2,1/2)$ density restricted to this interval. Define $\bar q$ to be its mean. The determinant orientation chooses a sign of the Euclidean normal's time component and preserves the normalized law of $q$. The coframe lapse $s_*$ remains an independent chi variable of dimension four (DS-B97a, DS-B97b).

<!-- CLAIMS: C-004 -->
Define $A=\sum_{\mu<\nu}|a_{\mu\nu}|^2$, $B_0=\sum_{\mu<\nu}|b_{\mu\nu}|^2$, and $D=\sum_\mu|\sum_{\nu>\mu}a_{\mu\nu}-\sum_{\rho<\mu}a_{\rho\mu}|^2$. The squared spatial projection of the frame has Gram eigenvalues $1,1,1-q$. The trace of its projected two-form Gram matrix is $3-2q$ and the complementary time–space trace is $2q$. Conditional on $q$, proper right rotations make the corresponding averaged matrices scalar. The expected squared norm of the Euclidean two-minor matrix of $R$ is $36$. Before conditioning, the eighteen Gaussian two-minors of the column matrix each have second moment two, and the orthonormal frame preserves the squared two-minor norm. The factor $R$ is independent of the conditioning. Thus the boost part contributes $12(3-2q)$ in conditional expectation and the shift-containing rotation part contributes $24q$. The remaining rotation minors are lapse times spatial entries, contributing $4\cdot4(3-q)$. Cross terms between distinct spatial cofactor columns cancel by proper coordinate sign rotations, giving $\mathbb E D=2\mathbb E A$. Consequently
$$
\mathbb E(A,B_0,D)=(36-24\bar q,\ 48+8\bar q,\ 72-48\bar q).
$$

<!-- CLAIMS: C-005 -->
The scaled volume is $s_*\det R\sqrt{1-q}$. The chi degrees of the diagonal of $R$ are $4,3,2$, independently. Thus $\overline V=\mathbb E V_x=(9\pi/4)\mathbb E\sqrt{1-q}$ and $\operatorname{Var}V_x=96(1-\bar q)-\overline V^2$, with expectations under $q<1/2$ (DS-B97a, DS-B97b).

## Integrated fluctuation limit

<!-- CLAIMS: C-006 -->
A radial link has $\epsilon_h\mathbb E\cosh r\to2$ and $\epsilon_h^2\mathbb E\sinh^2r\to6$. For the four-factor plaquette the scaled radial second moment tends to $(3/4)(4\cdot6/3)^4$. With the endpoint projections of shared links included, the conditional variance of $\epsilon_h^4Y_x$ tends to $1792A+(2048/3)B_0+128D$. These link contractions use independent left and right angular Haar averages. Conditioning coframes does not change their coefficients since the link law is unchanged. Distinct roots have zero conditional curvature covariance. Distinct plaquettes can share one edge, and only edge endpoint projections contribute to the covariance after averaging the other links. The two endpoint contributions are based at the plaquette root. The conditional curvature means are zero, so curvature is also uncorrelated with volume (DS-G98t, DS-B97b).

<!-- CLAIMS: C-007 -->
Under the conditioned positive reference, for smooth real test functions $f,g$ on the torus the two random sums $h^2\sum_x f(x)\epsilon_h^4Y_x$ and $h^2\sum_xg(x)(V_x-\overline V)$ converge to two independent Gaussian families on finite collections of tests. Within each family the covariances are $\sigma_C^2\int f_1f_2$ and $\sigma_V^2\int g_1g_2$, respectively. The variances are $\sigma_C^2\int f^2$ and $\sigma_V^2\int g^2$, with $\sigma_C^2=1792\mathbb E A+(2048/3)\mathbb E B_0+128\mathbb E D$ and $\sigma_V^2=\operatorname{Var}V$. The sums have finite-range dependence and uniformly bounded moments of every fixed order. The coframe moments remain bounded since the conditioning costs only the fixed probability $p$ at a site. For cumulant order $k>2$, only $O(h^{-4})$ connected tuples contribute and the prefactor is $h^{2k}$. The second cumulants are Riemann sums of the variances. The limiting Gaussian moments determine the laws of all real linear combinations, which gives the stated finite-collection convergence (DS-G98t, DS-B97b).

## Phase and raw coordinates

<!-- CLAIMS: C-008 -->
If $h^2\zeta_h\to z$, adding the deterministic centering $\zeta_h\overline V/\bar\kappa$ to the phase gives the limiting characteristic factor
$$
\exp[-(\sigma_C^2/4+z^2\sigma_V^2)/(2\bar\kappa^2)] .
$$
The replays give $\bar q\simeq0.312015401529$, $\sigma_C^2\simeq92863.83909693$, $\overline V\simeq5.837742899169$, and $\sigma_V^2\simeq31.967279296418$. For $z=0$ and $\bar\kappa=32$ the modulus is about $1.193640172467\times10^{-5}$ (DS-B97b).

<!-- CLAIMS: C-009 -->
This is a normalized integrated geometry phase and fluctuation result at the chosen scaling. Every fixed nonempty collection of tracked raw coframes or links still escapes compact cylinders, because the probability of those cylinders in the reference is bounded by their unconditioned probability divided by a fixed finite product of spacelike probabilities. The phase normalizer has nonzero limiting modulus, so the total-variation cylinder bound persists. The calculation controls integrated curvature and volume sums, with no unscaled tight geometry measure or fermionic feedback asserted (DS-G98t, DS-B98x, DS-B97b).

<!-- CLAIMS: C-010 -->
![Phase modulus at fixed curvature parameter \(\bar\kappa=32\) as the centered cosmological parameter varies (DS-B97b).](sl2_spacelike_phase_refinement_figure.pdf)
