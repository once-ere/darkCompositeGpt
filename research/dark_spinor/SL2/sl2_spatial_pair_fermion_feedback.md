# Fermion and off-shell vertex feedback from the spatial quartic

## The common pair-line variation

<!-- CLAIMS: C-001 -->
Use the flat periodic box of side $2\pi$ and the heat-smoothed quartic pair law at fixed spatial heat time $\tau>0$. The component index $j=\sigma,\pi$ labels the amplitude and phase. With boson momentum $K=(\mathbf K,K_4)\in\mathbb Z^4$ and $\mathbf K\ne0$, write $c_j(K)=D_j(K^2)/N$ for its Gaussian covariance. The positive amplitude and phase spectral measures have finite total weights. Let $v_j$ be the smoothed variance at a site. The variation per unit quartic coupling at zero coupling, from the same two-point response for both fermion calculations below, is
$$
\dot c_j(K)=-c_j(K)^2 e^{-2\tau|\mathbf K|^2}(12v_j+4v_{j'}).
$$

<!-- CLAIMS: C-002 -->
Here $j'$ is the other pair channel. The fixed background mass is $m>0$. The Gaussian pair law and its quartic change are prescribed inputs to this single-exchange variation (DS-B98t, DS-B98u, DS-B98v).

## Off-shell inverse and vertex with a common cutoff limit

<!-- CLAIMS: C-003 -->
Use Hermitian Euclidean gamma matrices $\gamma_\mu$, with $\gamma_\mu\gamma_\nu+\gamma_\nu\gamma_\mu=2\delta_{\mu\nu}I$. Define $\gamma_5=\gamma_1\gamma_2\gamma_3\gamma_4$, $S(P)=(m-i\gamma\cdot P)/(m^2+|P|^2)$ and insertion matrices $M_\sigma=I$, $M_\pi=i\gamma_5$. For incoming and outgoing fermion momenta $P,P'$ write $Q=P'-P$ and let $\mathcal V=(2\pi)^4$ denote the box volume. The sum over $K$ below excludes the spatial zero mode. Fermion momenta in the box have integer spatial components and half-integer temporal components, corresponding to antiperiodic temporal boundary conditions. The formulas make sense for arbitrary real off-shell probe momenta as well (DS-B98v).

<!-- CLAIMS: C-004 -->
Expanding the inverse to one pair exchange gives the inverse variation $-\dot c_j M_j S M_j$ at each internal momentum. In a vector background the variation of $S$ is $-S(i\gamma_\mu)S$. Thus the corresponding charge-one vertex variation is
$$
\begin{aligned}
\dot F(P)&=-\mathcal V^{-1}\sum_{K,j}
  \dot c_j(K)M_j S(P-K)M_j,\\
\dot\Gamma_\mu(P',P)&=\mathcal V^{-1}\sum_{K,j}
  \dot c_j(K)M_j S(P'-K)i\gamma_\mu S(P-K)M_j.
\end{aligned}
$$

<!-- CLAIMS: C-005 -->
The internal covariance derivative is bounded in absolute value by a constant times $e^{-2\tau|\mathbf K|^2}/(K_4^2+|\mathbf K|^2)^2$, since $D_j(K^2)\le S_j/K^2$ for total spectral weight $S_j$. The massive spinor propagator has a bounded norm. The temporal sum is finite at all allowed spatial transfers, and the heat factor makes the spatial sum finite. The two exchange variations converge absolutely at all finite external momenta without a fermion momentum subtraction in this increment (DS-B98v).

## Ward identity and transverse component

<!-- CLAIMS: C-006 -->
For each internal momentum the identity
$$
S(P'-K)i\gamma\cdot Q\,S(P-K)=S(P-K)-S(P'-K)
$$
implies $Q_\mu\dot\Gamma_\mu=\dot F(P')-\dot F(P)$. This also holds after contraction of the absolutely convergent sum. Thus the dependence of the vertex on the changed pair covariance and the corresponding inverse variation use identical conventions and signs. The Ward identity concerns the longitudinal contraction. The full matrix sum provides the components orthogonal to $Q$ as well (DS-B98v).

<!-- CLAIMS: C-007 -->
For a check take $P'=\tfrac12 e_4$ and $P=-\tfrac12 e_4$, where $e_4$ is the temporal coordinate vector. To measure the scalar inverse shift use $\operatorname{tr}\dot F(P')/4$. Project each vertex component $V_\mu=-i\operatorname{tr}(\gamma_\mu\dot\Gamma_\mu)/4$ without summing over $\mu$. For the first perpendicular vertex define the bivector projection $-\operatorname{tr}(\gamma_4\gamma_1\dot\Gamma_1)/4$. The two pair channels have opposite signs in the even Clifford grades and the same sign in the odd grades, because inserting $i\gamma_5$ on both sides has this action. Direct expansion of the propagator products gives the projected loop evaluated by Rust. The spatial shell average of $K_1^2$ equals $|\mathbf K|^2/3$ by permutation symmetry (DS-B98v).

## Reference and scope

<!-- CLAIMS: C-008 -->
At $m=0.5$, $N=3$, $\tau=0.25$, use $v_\sigma\simeq0.159491276989$ and $v_\pi\simeq0.423084922378$. The common pair spectra have continuous density $I_j/[\pi(R_j^2+I_j^2)]$ in $\ell=\log(\nu/(4m^2))$. Define $\beta=\sqrt{1-e^{-\ell}}$, $R_0=(-2+\beta[\ell+2\log(1+\beta)])/(8\pi^2)$, $R_\sigma=.02-.05e^{-\ell}-\beta^2 R_0$, $R_\pi=.02-R_0$, $I_\sigma=\beta^3/(8\pi)$ and $I_\pi=\beta/(8\pi)$. The phase also has a point weight $50$ at $\nu=0$. At temporal boson cutoff $24$ and spatial component cutoffs $12$ in Rust and $10$ in Wolfram, both programs give a scalar inverse shift about $-2.65926249$, $V_1\simeq-1.93899252$, and $V_4\simeq-4.06011650$. The perpendicular bivector is approximately $1.36744433$. Rust repeats the sums with temporal cutoffs $64$ and $128$ and verifies the Ward comparison with the inverse (DS-B99q, DS-B98t, DS-B98v).

<!-- CLAIMS: C-009 -->
These are derivatives of the one-exchange approximation for the specified flat matter background. The matrix response includes off-shell transverse feedback from the changed pair line. The calculation holds the mass and the vector covariance fixed. The neutral pair line is held fixed under the external-current variation. This does not give the fully self-consistent microscopic equations or their solution (DS-B98v).
