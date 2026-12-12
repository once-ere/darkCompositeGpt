# Fermions on the rough-time correlated SL2 geometry

## A Dirac operator without time derivatives of the coframe

<!-- CLAIMS: C-001 -->
Use the unit four-torus with zero-shift coframe $E=\operatorname{diag}(s,T)$, $s=e^l>0$, real upper triangular $T$ with positive diagonal, and spin connection in temporal gauge $A_0=0$. Its real coframe and spatial connection coordinates have independent periodic Gaussian oscillators at each spatial mode $k$, with $\omega_k=(1+4\pi^2|k|^2)^6$ and time-frequency variances $[(2\pi n)^2+\omega_k^2]^{-1}$. The law has continuous time paths and one continuous spatial derivative. In the chiral spinor basis take Hermitian Euclidean Dirac matrices $\gamma^a$ with $\{\gamma^a,\gamma^b\}=2\delta^{ab}I$ and $\Omega_i=\operatorname{diag}(A_i,-A_i^\dagger)$. For $i=1,2,3$ put $B_i=\sum_{a=1}^3\gamma^a(T^{-1})^i{}_a$. The spatial Dirac operator in coordinate $L^2$ is
$$
K_{\rm sp}=-i\sum_{i=1}^3
 \left[B_i\partial_i+\tfrac12\partial_iB_i+
 \tfrac12(B_i\Omega_i-\Omega_i^\dagger B_i)\right].
$$
These spatial derivatives are meaningful with the stated reference regularity (DS-G99d, DS-G99j, DS-G99l).

<!-- CLAIMS: C-002 -->
Let $S=s^{1/2}$ denote the positive multiplication operator. Use the auxiliary operator $\widetilde K=-i\gamma^0\partial_t+S K_{\rm sp}S$ on the first Sobolev space $H^1$ of periodic spinors. It has constant time-derivative coefficient and continuous spatial leading coefficients $s B_i$ with bounded spatial derivatives. Its formal symmetry only integrates by parts in the directions where the corresponding coefficients have a derivative. For smooth coframes the usual symmetrized time term obeys the identity
$$
S\big[-i\gamma^0(s^{-1}\partial_t+\tfrac12\partial_t(s^{-1}))\big]S
=-i\gamma^0\partial_t.
$$
Thus define the physical operator on rough lapses by $K=S^{-1}\widetilde K S^{-1}$ with domain $S H^1$. This domain deals with the rough time derivative of the lapse without differentiating a time-Hölder coefficient (DS-G99l).

<!-- CLAIMS: C-003 -->
To establish self-adjointness, freeze the continuous leading coefficients of $\widetilde K$ on small coordinate patches. The frozen symbol has square $\xi_0^2+s^2|(T^{-1})^\mathsf{T}\boldsymbol\xi|^2$ times the identity, uniformly positive for unit $\xi$ on each sample. The Fourier graph estimate for the frozen operator and a partition of unity give an estimate of the $H^1$ norm by a constant times $\|\widetilde K f\|_2+\|f\|_2$. The variation of the coefficients is absorbed on each sufficiently small patch. The estimate also holds uniformly along an interpolation between the identity spatial coefficient matrix and $sT^{-1}$, since these triangular matrices have positive diagonal along the entire interpolation. Interpolate the two formally symmetric full operators linearly, keeping the derivative correction tied to the interpolated principal coefficient. For both signs of $i$, symmetry gives $\|(\widetilde K\pm i)f\|_2\ge\|f\|_2$. The graph estimate yields a uniform inverse bound from $L^2$ to $H^1$ along the interpolation whenever the inverse exists. The method of continuity from the constant-coefficient Dirac operator proves surjectivity at both signs and thus self-adjointness. Multiplication by the bounded invertible $S^{-1}$ on both sides gives self-adjointness of $K$, since the adjoint-domain test then reduces to the one for $\widetilde K$ (DS-G99l).

## Cutoff removal with the fermion determinant

<!-- CLAIMS: C-004 -->
In this domain add the bounded real current term $B(J)=s^{-1}\gamma^0J_0+\sum_i B_iJ_i$ for a bounded real periodic source $J$. Add a constant neutral pseudoscalar through $K_{J,\Delta}=K+B(J)+\Delta\gamma_5$, with $\gamma_5=\gamma^0\gamma^1\gamma^2\gamma^3$. The unpaired operator anticommutes with $\gamma_5$ since $S$ is scalar, $B_i$ anticommute, and $\Omega_i$ commute with it. Consequently $K_{J,\Delta}^2=(K+B(J))^2+\Delta^2 I$. For $m>0$, $(m+iK_{J,\Delta})^{-1}$ has norm at most $1/m$. The resolvent can also be written as
$$
(K_{J,\Delta}-z)^{-1}
=S\big[\widetilde K+S(B(J)+\Delta\gamma_5)S-zs\big]^{-1} S
$$
for nonreal $z$. The middle inverse maps $L^2$ to $H^1$ for each geometry sample (DS-G99l).

<!-- CLAIMS: C-005 -->
The graph constants have finite moments under the common Gaussian reference, uniformly for spatial truncation and temporal Fejér averaging. One can take a time Hölder exponent $\gamma=1/8$. The dyadic Gaussian increment estimate in $L^p$ gives a norm bound by $\mathrm{const}\sqrt p\,(1+\log(2+\omega_k))^{3/2}\omega_k^{\gamma-1/2}$ for one mode. This follows by bounding the $L^p$ norm of the maximum of order $2^j$ increments at level $j$ by $\mathrm{const}\sqrt{p+j}\min(\omega_k^{-1/2},2^{-j/2})$, then summing with $2^{\gamma j}$. The bound remains spatially summable after one spatial derivative. Thus the Gaussian suprema and Hölder norms have $L^p$ bounds proportional to $\sqrt p$ and in particular exponential moments of their absolute values. Coframe norms, inverse norms and coefficient moduli have finite moments by the triangular coframe formulas. The freezing radius can be taken proportional to a positive power of the ratio of the ellipticity lower bound to one plus the coefficient Hölder norm. Its reciprocal and hence the partition derivative bounds have finite moments as well (DS-G99l).

<!-- CLAIMS: C-006 -->
The middle inverse factors through $H^1\hookrightarrow L^2$, whose singular values have summable sixth powers. The outer lapse multipliers are bounded, so the resolvent is in Schatten class $S_6$, with $S_6$ norm controlled by the preceding graph and coefficient bounds. Removing the field truncations gives convergence of the middle operators from $H^1$ to $L^2$ and of the exterior lapse multipliers in norm. The resolvent identity therefore gives $S_6$ convergence. This also works with bounded current insertions and with a fixed constant $\Delta$ (DS-G99l).

<!-- CLAIMS: C-007 -->
Fix a Pauli–Villars scale $M>0$. The one-flavor determinant exponent is
$$
\Phi[J,\Delta]=-\int_{[0,M^2]^3}
 \operatorname{Tr}(m^2+t_1+t_2+t_3+K_{J,\Delta}^2)^{-3}\,d^3t .
$$
It is real, finite and nonpositive. The trace uses a product of six resolvents and is trace class. Source derivatives insert additional bounded current matrices and resolvents, so they converge in trace norm with the field cutoffs. A spinor trace cutoff is applied to the resolved product. The geometry phase weight may include the distributional temporal curvature: for the even spatial weight and imaginary temporal phase constructed in this sector, its modulus is bounded by one and it converges in probability along cutoff removal. Multiplying it by $\exp(n_f\Phi[J,\Delta])$ for $n_f$ flavors, and by the optional homogeneous pairing cost $\exp[-\Delta^2 V/(4G)]$ for $G>0$, gives a bounded weight. Dominated convergence in probability gives convergence in first mean, including the normalized continuum measure wherever its limiting normalizer is nonzero. At zero temporal phase the weights are positive and the normalizer is nonzero, hence it stays nonzero near zero phase (DS-G99e, DS-G99f, DS-G99k, DS-G99l).

## Coupled response and homogeneous saddle in this sector

<!-- CLAIMS: C-008 -->
Write $\langle\cdot\rangle$ for the normalized determinant-weighted expectation and $s_u=D_u\Phi$, $s_{uv}=D_uD_v\Phi$. The polarization and unamputated vertex are obtained by source differentiation as
$$
-n_f\langle s_{uv}\rangle-n_f^2\operatorname{Cov}(s_u,s_v),\qquad
\langle R\,iB(u)\,R\rangle-n_f\operatorname{Cov}(R,s_u),
\quad R=(m+iK_{J,\Delta})^{-1}.
$$
Here $\operatorname{Cov}(X,Y)=\langle XY\rangle-\langle X\rangle\langle Y\rangle$. Multiplication by a smooth Abelian phase preserves $S H^1$, so the same gauge Ward identity follows from covariance of the operator and invariance of the determinant trace. At periodic transfer in the unit torus the Fourier matrix elements and the transverse projection converge. The positive law has invertible averaged external momentum blocks at constant source, since each conditional massive resolvent is strictly accretive. A sufficiently small coupling to a positive bare inverse gives the screened transverse inverse by a geometric series, using the uniform source-wave bound on polarization from the trace estimates (DS-G99f, DS-G99l).

<!-- CLAIMS: C-009 -->
At zero temporal phase, put $x=\Delta^2$. The unpaired $K+B(J)$ is independent of $x$ and the determinant shifts by $x$ in the positive squared operator. At $J=0$ the derivative of $-\log Z(x)$ is $\langle V\rangle_x/(4G)-n_f\langle\partial_x\Phi[0,\sqrt{x}]\rangle_x$. The determinant derivative is positive and finite, so a nonzero minimizing homogeneous $x$ exists for $G>\langle V\rangle_0/(4n_f\langle\partial_x\Phi[0,\sqrt{x}]\rangle_{x=0})$. This is the sufficient onset condition from the negative derivative at zero and the decay of $Z(x)$ at infinity from $V>0$. Thus the fixed-scale response and the homogeneous saddle extend to this rough-time geometry. These statements do not establish reflection positivity after the nonlocal determinant is included, remove the Pauli–Villars scale, or solve momentum-dependent pairing (DS-G99g, DS-G99l).

## Cusp-lapse check

<!-- CLAIMS: C-010 -->
For a spatially constant lapse $s(t)=1+|\sin(2\pi t)|$, no connection, and the zero-spatial-momentum spinor sector, let $\tau(t)=\int_0^t s(u)\,du$. Multiplication by $\sqrt{s(t)}$ transports the time-only Dirac eigenfunctions on the $\tau$ circle to the coordinate $L^2$ space. The period is $1+2/\pi\simeq1.636619772368$ and the first nonzero temporal frequency is approximately $3.839123425773$. At $m=0.7$, $M=2.5$, the one-flavor subtracted log determinant in that sector is approximately $-3.556227547372$. Rust sums the Fourier modes and Wolfram evaluates the periodic oscillator determinant in its hyperbolic sine form. This checks a nondifferentiable lapse example (DS-G99l).
