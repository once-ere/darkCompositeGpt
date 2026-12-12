# Inverse spatial metric moments in the unbounded coframe reference

## Spatial coframe geometry

<!-- CLAIMS: C-001 -->
Consider the positive time-gauge coframe reference with spatial block $B$ whose nine entries are independent centered Gaussians of variance $1/\delta$, conditioned on $\det B>0$. The spatial block is independent of lapse and shift in this reference. Use the scaled block $B_*=\sqrt{\delta}B$. Its columns $c_1,c_2,c_3$ have unit variance before the orientation restriction. Use the positive spatial-block Gram metric $g=B^\mathsf T B$, with frame rows and coordinate columns in $B$. The intrinsic Dirichlet energy for this Gram metric has coefficient $(\det B)\,g^{-1}$ in coordinate volume, without a lapse multiplier. The project time-column gauge also permits a time-row shift $\beta$ in the spatial columns. On those coordinate slices the positive candidate from the Lorentz pullback is $B^\mathsf T B-\beta\beta^\mathsf T$. The Gram coefficient studied here uses the spatial block alone. A Dirichlet energy is the quadratic form in spatial derivatives, with this coefficient contracting the derivative components. The volume factor is nonnegative on the chosen orientation (DS-G98t, DS-B98x, DS-B98z).

<!-- CLAIMS: C-002 -->
For the scaled spatial block put $A=|c_1\times c_2|$ and $n=(c_1\times c_2)/A$, defined off the probability-zero collinearity event. Let $Z=n\cdot c_3$. Since $\det B_*=AZ$, the positive determinant condition is $Z>0$. Conditional on the first two columns, $Z$ is a standard normal before the restriction. After restriction it has the half-normal density $\sqrt{2/\pi}\,e^{-z^2/2}$ on $z>0$ and remains independent of the first two columns. The scaled inverse metric has $(g_*^{-1})^{33}=1/Z^2$. Indeed the third row of $B_*^{-1}$ is $n^\mathsf T/Z$, by its contractions with the three columns. It follows that the scaled spatial coefficient in this direction is
$$
\alpha_*=(\det B_*)(g_*^{-1})^{33}=A/Z,\qquad
(\det B)g^{33}=\delta^{-1/2}\alpha_* .
$$

<!-- CLAIMS: C-003 -->
The coefficient is positive. The power of $\delta$ follows from the degree three of the determinant and the degree minus two of the inverse metric under coframe scaling (DS-B98z).

## The inverse moment and a local degeneracy cutoff

<!-- CLAIMS: C-004 -->
By Gram–Schmidt, $A$ is the product of the length of the first standard Gaussian column in three dimensions and the length of the perpendicular projection of the second in two dimensions. Conditional on the first column, this perpendicular length has the two-dimensional chi law independent of the first. Their means multiply to $2$. Thus $\mathbb E A=2$. A cutoff $Z\ge\eta>0$ gives the unnormalized truncated expectation
$$
\mathbb E[\alpha_*\,\mathbf1_{\{Z\ge\eta\}}]
=2\sqrt{2/\pi}\int_\eta^\infty e^{-z^2/2}\,\frac{dz}{z}
=\sqrt{2/\pi}\,E_1(\eta^2/2),
\qquad
E_1(x)=\int_x^\infty e^{-t}\,\frac{dt}{t}.
$$

<!-- CLAIMS: C-005 -->
Splitting the integral at one and using $e^{-z^2/2}=1+O(z^2)$ near zero gives $2\sqrt{2/\pi}\log(1/\eta)+O(1)$. Hence the averaged coefficient of the spatial Dirichlet form in this direction is already infinite in the positive product reference, even with the determinant factor. Without the determinant, $\mathbb E(g_*^{-1})^{33}=\mathbb E Z^{-2}$ also diverges, by the positive half-normal density at zero (DS-B98z).

<!-- CLAIMS: C-006 -->
An equivalent indication of the large coefficient is $x\,\mathbb P(\alpha_*>x)\to2\sqrt{2/\pi}$. Indeed conditional on $A$, the event is $Z<A/x$. The half-normal distribution function divided by its argument tends to $\sqrt{2/\pi}$ at zero and is bounded by that constant. Dominated convergence uses $\mathbb E A=2$ (DS-B98z).

## Numerical check and implication

<!-- CLAIMS: C-007 -->
Both programs recover the logarithmic coefficient $1.595769121606$. The truncated coefficient at $\eta=10^{-3}$ is approximately $11.115682939205$. The calculation shows why replacing spatial Fourier smoothing by a coframe-dependent Laplacian in the full product geometry requires more than the constant-metric estimates. The raw-coordinate normalization condition concerns the concentration of the measure, while the inverse-metric moment here concerns near-degenerate spatial blocks even after rescaling. The computation uses the independent positive geometry reference. A pure geometry phase changes marginal integrals by cancellation, while its modulus on the full reference is one before normalization. A correlated matter weight could change the absolute weight near degeneracy. The result gives neither a theorem excluding such a construction nor a uniform heat-kernel estimate for it (DS-B98t, DS-B98x, DS-B98z).
