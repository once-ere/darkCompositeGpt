# Spacelike slices of the SL2 coframe reference

## The actual Lorentz pullback

<!-- CLAIMS: C-001 -->
Use the project time-column gauge with coframe rows indexed by Lorentz frame and columns by coordinates. The three spatial columns comprise a real $4$ by $3$ matrix with time row $\beta^\mathsf T$ and spatial rows $B$, with $\det B>0$. In the positive reference, rescale the spatial columns by $\sqrt{\delta}$, where $\delta>0$ is the Gaussian coframe damping. Before imposing orientation, the resulting matrix $V$ has independent standard normal entries. The orientation condition retains $\det B>0$. The positive candidate slice metric is
$$
G=V^\mathsf T J V,\qquad J=\operatorname{diag}(-1,1,1,1).
$$

<!-- CLAIMS: C-002 -->
The sign is chosen so a spacelike coordinate slice has $G>0$. This uses the time-row shift as well as the spatial block, unlike the spatial-block Gram metric $B^\mathsf T B$ alone (DS-G98t, DS-B98z, DS-B97a).

## Spacelike probability

<!-- CLAIMS: C-003 -->
Write the thin QR factorization $V=Q R$, where the three columns of $Q$ are Euclidean orthonormal and $R$ is upper triangular with positive diagonal. In the Gaussian reference the frame $Q$ is uniform on orthonormal three-frames in $\mathbb R^4$ and independent of $R$. This follows by applying Gram–Schmidt to the Gaussian columns, with each projected length independent of its normalized direction and of the preceding frame. Put $z=Q^\mathsf T e_0$ for the Euclidean unit time vector $e_0$, and $q=|z|^2$. Then $G=R^\mathsf T(I-2zz^\mathsf T)R$. The two eigenvalues perpendicular to $z$ are one and the third is $\lambda=1-2q$. Thus the slice is spacelike precisely when $q<1/2$ (DS-B97a).

<!-- CLAIMS: C-004 -->
Let $u$ be the oriented Euclidean unit normal to the columns of $Q$. The spatial orientation condition selects the sign of $u_0$. It leaves the distribution of $u_0^2$ unchanged because the uniform unit normal has symmetric sign and the condition does not involve $R$. The scalar $q=1-u_0^2$ has the $\operatorname{Beta}(3/2,1/2)$ law, obtained by normalizing a standard Gaussian in four dimensions and taking the ratio of the three spatial squares to all four. Integration of its density $(2/\pi)\sqrt{q/(1-q)}$ gives
$$
\mathbb P(G>0\mid\det B>0)=\frac12-\frac1\pi\simeq0.181690113816 .
$$

<!-- CLAIMS: C-005 -->
For comparison, constraining $M$ independent sites to give spacelike coordinate slices therefore has probability $(1/2-1/\pi)^M$ under this positive product reference. Imposing the condition changes the reference by a volume-dependent normalization. The condition is scale invariant in the original coframe damping (DS-G98t, DS-B97a).

## Finite mean of the spatial energy coefficient after conditioning

<!-- CLAIMS: C-006 -->
For a positive slice metric the coefficient of its intrinsic scalar Dirichlet energy in coordinate volume is $\sqrt{\det G}\,G^{-1}$. It contains no lapse factor. Let $\widehat z=z/|z|$ off the probability-zero event $z=0$. Direct inversion gives
$$
\sqrt{\det G}\,G^{-1}
=\det R\,R^{-1}
\left[\sqrt\lambda(I-\widehat z\widehat z^\mathsf T)
       +\lambda^{-1/2}\widehat z\widehat z^\mathsf T\right]R^{-\mathsf T}.
$$

<!-- CLAIMS: C-007 -->
At fixed $q$, the direction $\widehat z$ is uniform on the unit two-sphere. Proper right rotations of the three orthonormal frame columns preserve $q$ and the determinant orientation, and act transitively on that direction. The conditional direction remains independent of $R$. Averaging gives a scalar factor $[2\sqrt\lambda+\lambda^{-1/2}]/3$ multiplying $\det R\,(R^\mathsf T R)^{-1}$. The scalar factor has a finite expectation conditioned on $q<1/2$ because the density of $q$ is finite at $1/2$ and the singularity is only $(1-2q)^{-1/2}$ (DS-B97a).

<!-- CLAIMS: C-008 -->
In the Gaussian spatial-column matrix, the unweighted Euclidean factor $\det R\,(R^\mathsf T R)^{-1}$ also has finite mean. To compute its $33$ entry, use the area of the first two columns and the length of the orthogonal projection of the third. The area has mean $\mathbb E[\chi_4]\mathbb E[\chi_3]=3$. The projected length has chi distribution with two degrees of freedom, independently of the area, and its inverse has mean $\sqrt{\pi/2}$. The $33$ entry is the area divided by that length, by the Schur complement formula for the inverse of the Gram matrix. Right rotation invariance of the Gaussian matrix makes the mean the same in each diagonal entry. Thus the conditional mean coefficient for the scaled actual slice is isotropic with diagonal value
$$
3\sqrt{\pi/2}\,
 \mathbb E\left[\left.\frac{2\sqrt{1-2q}+(1-2q)^{-1/2}}{3}\right|q<1/2\right]
 \simeq 4.549900854852 .
$$

<!-- CLAIMS: C-009 -->
The raw coefficient at damping $\delta$ has an additional factor $\delta^{-1/2}$. This follows directly by reversing the coframe rescaling. The conditional squared moment of a diagonal coefficient still diverges. At fixed $R$ and nonzero projection of $R^{-\mathsf T}e_i$ on $\widehat z$, the square of its positive parallel term behaves as a positive constant divided by $1-2q$. The conditional $q$ density is positive near $1/2$, and the angular projection is nonzero almost surely. This is the near-lightlike endpoint of the actual slice metric (DS-B97a).

## Scope of the modified geometry input

<!-- CLAIMS: C-010 -->
Spacelike conditioning gives a positive intrinsic slice operator and a finite first moment for its scaled energy coefficient. It is an explicit modification of the coframe reference. The conditioning changes the weight of near-degenerate blocks relative to the unrestricted spatial-block calculation, where a determinant-weighted diagonal coefficient had an infinite first moment. A finite mean does not supply uniform ellipticity, nor a joint oscillatory limit with the noncompact links. The coupled measure, its normalization under four-dimensional refinement, and the fully dressed microscopic responses remain unresolved (DS-B98x, DS-B98z, DS-B97a).
