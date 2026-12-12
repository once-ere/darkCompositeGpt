# Finite-cell links under the spacelike normalized geometry phase

## Removing a finite set from the integrated phase

<!-- CLAIMS: C-001 -->
Use the spacelike-conditioned product reference on the four-dimensional unit torus. The mesh has spacing $h$ and the independent rescaled coframes and damped links use damping parameters $\delta_h,\epsilon_h\downarrow0$. Use the centered geometry phase with running curvature coupling $\kappa_h=\bar\kappa/(\delta_h\epsilon_h^4)$ and centered cosmological parameter $h^2\zeta_h\to z$ for finite $z$. Let $S_h$ denote this centered phase and $Z_h=\mathbb E_0e^{iS_h}$ its positive-reference integral. In this regime $Z_h$ tends to a nonzero factor, by the integrated curvature and volume fluctuation calculation (DS-B97b, DS-B97g, DS-B97j).

<!-- CLAIMS: C-002 -->
Select any set of $m_h$ primitive site coframes and individual links at the mesh. Remove from $S_h$ every site term whose support touches this set, giving $S_h'$. Each selected coordinate touches at most a fixed number of site terms, because the interaction here is a sum of plaquette and volume contributions. The absolute first moment of each removed centered term is bounded by a uniform constant times $h^2$. The coframe and link moments after rescaling are uniformly bounded and the phase coefficients of the scaled curvature and centered volume sums are both $O(h^2)$. Therefore $\mathbb E_0|S_h-S_h'|\le C h^2 m_h$ (DS-B97b, DS-B97j).

<!-- CLAIMS: C-003 -->
The remaining phase is independent of any bounded function $F$ of the selected raw coordinates under the positive product reference. Using $|e^{it}-e^{iu}|\le |t-u|$, one obtains
$$
\left|\frac{\mathbb E_0[F e^{iS_h}]}{Z_h}-\mathbb E_0 F\right|
 \le \frac{2 C\|F\|_\infty h^2 m_h}{|Z_h|}.
$$

<!-- CLAIMS: C-004 -->
This is a total-variation bound on the corresponding marginal. In particular the phase-normalized law of any fixed number of cells or links approaches their positive product reference marginals even when the selected coordinates vary with $h$. The statement also holds for growing families with $h^2m_h\to0$. The collective curvature and volume fluctuations need not have the same law as under the positive reference because their observables use a macroscopically growing number of coordinates (DS-B97g, DS-B97j).

## What scalar rescaling does to one link

<!-- CLAIMS: C-005 -->
In the Cartan parametrization of $\mathrm{SL}(2,\mathbb C)$ write $U=k_1\operatorname{diag}(e^{r/2},e^{-r/2})k_2$ with $k_1,k_2\in \mathrm{SU}(2)$ taken from independent compact Haar variables for the radial ensemble. Let $y=\epsilon\cosh r$ for link damping $\epsilon>0$. Its normalized density is proportional to $e^{-y}\sqrt{y^2-\epsilon^2}$ on $y\ge\epsilon$. By dominated convergence $y$ tends to a gamma variable of shape two and rate one. The squares of the singular values of $W_\epsilon=\sqrt\epsilon U$ are
$$
y+\sqrt{y^2-\epsilon^2},\qquad
\frac{\epsilon^2}{y+\sqrt{y^2-\epsilon^2}} .
$$

<!-- CLAIMS: C-006 -->
Thus in law $W_\epsilon$ tends to $W=\sqrt{2y}\,k_1\operatorname{diag}(1,0)k_2$, a nonzero rank-one matrix. Its determinant is zero. At positive $\epsilon$, $\det W_\epsilon=\epsilon$. The Frobenius norm squared of $W_\epsilon$ is $2y$, with mean tending to four. The mean square of its small singular value, divided by $\epsilon^2$, tends to one half. For the latter limit the radial integrand $\sqrt{y^2-\epsilon^2}/(y+\sqrt{y^2-\epsilon^2})$ is at most one half and converges to one half at every positive $y$ (DS-B97j).

<!-- CLAIMS: C-007 -->
A deterministic scalar normalization $a_\epsilon$ can give a tight matrix family only when $|a_\epsilon|/\sqrt\epsilon$ is bounded as $\epsilon\downarrow0$. Otherwise on a subsequence the norm diverges in probability since $\sqrt\epsilon U$ has a limiting norm with no atom at zero. In the bounded case $a_\epsilon^2\to0$ and every finite subsequential limit has determinant zero. Consequently scalar renormalization of this local ensemble cannot give a limiting invertible link. For the Lorentz representation acting on Hermitian $2$ by $2$ matrices by $X\mapsto UXU^\dagger$, the rescaled action $\epsilon L(U)$ tends to $X\mapsto W X W^\dagger$. Its range is one real null direction because $W$ has rank one and the Hermitian image has zero determinant (DS-B97j).

## Check and scope

<!-- CLAIMS: C-008 -->
The Rust and Wolfram radial integrals agree on the approach to the limiting moments. At $\epsilon=0.01$ the mean scaled norm squared is about $4.000944495515$ and the normalized mean small singular value squared is about $0.493555503232$. Wolfram also verifies the rank of the exact limiting Lorentz action for representative compact rotations. The finite-cell total-variation estimate applies to the pure normalized spacelike geometry phase with nonzero limiting normalizer. It does not rule out a different coupling, a geometry-dependent renormalization, or a continuum measure built from nonlocal observables. It does rule out obtaining an invertible local link simply by multiplying the damped links by scalar factors in this phase limit (DS-B97b, DS-B97j).
