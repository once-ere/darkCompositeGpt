# The off-shell probe vertex of a massive spinor on correlated SL2 geometry

## A massive probe operator in the coframe frame

<!-- CLAIMS: C-001 -->
Use the unit four-torus and the correlated law of spacelike coframes and traceless complex spin connections. In its chosen gauge the coframe is $E=\left(\begin{smallmatrix}e^l&u^\mathsf T T\\0&T\end{smallmatrix}\right)$, where $u=z/\sqrt{1+|z|^2}$ and $T$ is real upper triangular with positive diagonal. Its real field coordinates and the connection coefficients have independent real Gaussian reference Fourier amplitudes of variance $(1+4\pi^2|k|^2)^{-8}$ at $k\in\mathbb Z^4$. Their Fourier series with two derivatives converge almost surely absolutely and uniformly. Let $\mathbb E$ denote expectation in one of the following laws, with nonzero normalizer: the positive density proportional to $\exp[-\lambda V-\kappa\mathcal I]$, or its normalized real Einstein–Cartan phase counterpart, with $\lambda,\kappa\ge0$ including zero. Here $V=\int\det E\,d^4x$, $\mathcal I$ is the integral of the squared coframe curvature norm against $\det E\,d^4x$, and the real phase is $\alpha\mathcal R-\xi V$ for Einstein–Cartan integral $\mathcal R$. In this model each normalized density is bounded in absolute value by the reciprocal of the magnitude of its normalizer (DS-G99a, DS-G99b, DS-G99c, DS-G99d).

<!-- CLAIMS: C-002 -->
For a Euclidean spinor probe choose constant Hermitian Euclidean Dirac matrices $\gamma^a$, satisfying $\{\gamma^a,\gamma^b\}=2\delta^{ab}I$. The positive spatial operator structure for this calculation is Euclidean in the chosen coframe frame. Put $B_\mu=\sum_a\gamma^a(E^{-1})^\mu{}_a$ and $\Omega_\mu=\operatorname{diag}(A_\mu,-A_\mu^\dagger)$ in the left and right spinor representation. In the coordinate $L^2$ inner product define
$$
\mathscr D=\sum_{\mu=0}^3\left[B_\mu\partial_\mu+\frac12\partial_\mu B_\mu
+\frac12(B_\mu\Omega_\mu-\Omega_\mu^\dagger B_\mu)\right].
$$
This is the formally skew part of $\sum_\mu B_\mu(\partial_\mu+\Omega_\mu)$. Its principal symbol at real cotangent vector $q$ is $i\sum_\mu B_\mu q_\mu$, whose square is $-|E^{-\mathsf T} q|^2 I$. It is elliptic for each reference sample because the coframe is continuously invertible on a compact domain. The skew-adjoint closure has domain $H^1$, the space of square-integrable spinors with square-integrable first weak derivatives. The elliptic estimate follows by freezing the leading coefficient, applying the Fourier estimate for the resulting invertible symbol and absorbing its difference on small coordinate patches. The estimate also applies to the maximal weak domain by mollification, since Lipschitz coefficient commutators with first-derivative mollifiers are bounded in $L^2$. Thus the formal skew-adjointness gives the same adjoint domain (DS-G99d).

<!-- CLAIMS: C-003 -->
For a real momentum parameter $P\in\mathbb R^4$ let
$\mathscr D_P=\mathscr D+i\sum_\mu P_\mu B_\mu$ and $S_P=(m+\mathscr D_P)^{-1}$, using a prescribed $m>0$. A quasiperiodic spinor has the form $e^{iP\cdot x}\phi(x)$ for periodic $\phi$, so untwisting the operator gives $\mathscr D_P=e^{-iP\cdot x}\mathscr D e^{iP\cdot x}$. Each inverse exists and has $L^2$ operator norm at most $1/m$ because $\mathscr D_P$ is skew adjoint. A real external Abelian current source changes $\partial_\mu$ to $\partial_\mu+iJ_\mu$. Differentiating the inverse inserts $iB_\mu$ with the inverse on both sides and an overall minus sign. Real parameters $P,P'$ describe the two quasiperiodic sectors connected by an external plane wave of momentum $P'-P$. This gives a probe response at arbitrary real transfer on the torus, with no infinite-volume limit assumed (DS-G99d).

## Exact averaged vertex and removal of the cutoffs

<!-- CLAIMS: C-004 -->
Let $C:\mathbb C^4\to L^2$ embed a spinor as a constant spinor on the unit torus. Define the averaged propagator and the unamputated current insertion by
$$
G(P)=\mathbb E[C^*S_PC],
\qquad \Lambda_\mu(P',P)=\mathbb E[C^*S_{P'}\,iB_\mu\,S_P C].
$$
At finite spinor Fourier cutoff let $\Pi_N$ be the orthogonal projection onto the retained spinor modes and compress $\mathscr D_P$ by $\Pi_N$. The compressed inverse still has norm at most $1/m$. For a right-hand side $f$, apply the compressed operator to $\Pi_N S_P f$. The residual is bounded in $L^2$ by coefficient bounds times $\|(I-\Pi_N)S_P f\|_{H^1}$, which tends to zero. If the geometry is Fourier-truncated jointly, the extra residual is bounded by the difference of the operators from $H^1$ to $L^2$ times $\|S_P f\|_{H^1}$. This difference tends to zero for each geometry sample. The uniformly bounded compressed inverses therefore converge strongly along joint cutoff removal (DS-G99d).

<!-- CLAIMS: C-005 -->
All $B_\mu$ are bounded by an integrable common random bound for the Fourier approximations. The inverse triangular coframe entries are bounded by polynomials in the off-diagonal entries times exponentials of absolute log coordinates. The sums of weighted absolute reference Gaussian amplitudes have finite exponential moments because their weights are summable, by Jensen's inequality applied with those weights. This supplies the needed domination for $\|B_\mu\|_\infty$. The bounded geometric densities and the inverse norm estimates now give joint convergence of $G,\Lambda_\mu$ along the geometry and spinor cutoffs, and also along grid refinement when the weights are evaluated using lattice curvature. The vertex formula retains the dependence of the two resolvents on the same geometry sample (DS-G99a, DS-G99b, DS-G99d).

<!-- CLAIMS: C-006 -->
For a positive geometry law $\operatorname{Re}\langle a,G(P)a\rangle=m\mathbb E\|S_PC a\|^2>0$ for every nonzero constant spinor $a$, so each four-by-four $G(P)$ is invertible. For a complex oscillatory law define the amputated vertex wherever the two propagator matrices are invertible:
$$
\Gamma_\mu(P',P)=G(P')^{-1}\Lambda_\mu(P',P)G(P)^{-1}.
$$
For sufficiently small real phase this invertibility persists on each fixed compact set of momenta from the positive law. Indeed the matrices depend continuously on $P$, the lowest positive accretivity bound is positive on that compact set, and convergence of the normalized phase density to the positive density gives uniform convergence of the propagators by the bound $1/m$. At arbitrary phase with nonzero normalization the unamputated insertion remains defined (DS-G99d).

<!-- CLAIMS: C-007 -->
With $Q=P'-P$, the resolvent identity gives $\sum_\mu Q_\mu\Lambda_\mu=G(P)-G(P')$ and hence $\sum_\mu Q_\mu\Gamma_\mu=G(P')^{-1}-G(P)^{-1}$ where defined. The transverse vertex at $Q\ne0$ is obtained by the coordinate projection $(\delta_{\mu\nu}-Q_\mu Q_\nu/|Q|^2)\Gamma_\nu$. This expression uses the full matrix insertion, including its components perpendicular to $Q$. The vertex at $Q=0$ is given by the unprojected formula. The calculation gives an exact conditional-normal, fixed-mass spinor response. Fermions are probes of the geometry here. The mass $m$ is an input, so this does not determine a condensate gap, fermionic feedback on the measure, or the self-consistent screened vertex (DS-G99d).

## Matrix check

<!-- CLAIMS: C-008 -->
Use a positive equal mixture of constant lapses $s=1,2$ with zero shift, identity spatial block and $A_\mu=0$. Take $m=0.7$, $P=(0.8,0.2,-0.3,0.4)$ and $P'=(0.45,-0.4,0.2,0.5)$. In either sample $S_P$ on the constant mode is the inverse of $m+i(\gamma^0 P_0/s+\sum_{i=1}^3\gamma^iP_i)$. With $t_\mu=\delta_{\mu0}-Q_\mu Q_0/|Q|^2$, the coefficient $-\tfrac i4\operatorname{tr}(\gamma^0\sum_\mu t_\mu\Gamma_\mu)$ is approximately $0.594072650083$. The same projection of the mean bare vertex is $0.626262626263$. Their difference comes from averaging the two environments before amputation. The two-lapse example verifies the exact Ward contraction and a nonzero transverse correction in this simpler law (DS-G99d).
