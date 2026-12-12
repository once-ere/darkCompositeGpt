# Positive bare kinetic terms and decoupling after independent axial matching

## A projected continuum trajectory

<!-- CLAIMS: C-001 -->
Use the flat Dirac projection with $N$ internal components and fixed mass $m>0$. The independently matched axial coefficient fixes the nonzero homogeneous saddle, oriented as $\sigma=m,\pi=0$ in the scalar and pseudoscalar auxiliary fields. Use a separate Abelian vector field $A_\mu$ with unit charge in the Dirac operator. Give the pair fields a positive chiral-symmetric bare kinetic coefficient $Nz_0$ with $z_0>0$ and give the vector field Maxwell inverse coefficient $Nb_0$ with $b_0>0$. Both bare coefficients are fixed along this trajectory. The scalar kinetic term is $Nz_0[(\partial\sigma)^2+(\partial\pi)^2]/2$ and the gauge term is $Nb_0F_{\mu\nu}F_{\mu\nu}/4$, with $F_{\mu\nu}=\partial_\mu A_\nu-\partial_\nu A_\mu$. They vanish at the homogeneous zero-gauge background and leave the stationary mass condition at its matched value (DS-B99n, DS-B99x, DS-B99y).

<!-- CLAIMS: C-002 -->
For Euclidean transfer $s=Q^2$ and a Feynman parameter $t=x(1-x)$, put $d=m^2+ts$ and use the parity-even Pauli–Villars determinant with mass shifts $j\Lambda^2$ and coefficients $1,-2,1$. The common loop factor is $I_\Lambda(x,s)=\log[1+\Lambda^4/(d(d+2\Lambda^2))]/(16\pi^2)$. Write $J_\Lambda(s)=\int_0^1 I_\Lambda(x,s)dx$ and $J_{T,\Lambda}(s)=\int_0^1tI_\Lambda(x,s)dx$. The three inverse covariances per Dirac component are (DS-B99n, DS-B99y).

<!-- CLAIMS: C-003 -->
$$
 k_\sigma=z_0s+2(s+4m^2)J_\Lambda,\qquad
 k_\pi=z_0s+2sJ_\Lambda,\qquad
 k_T=s(b_0+8J_{T,\Lambda}).
$$

<!-- CLAIMS: C-004 -->
The positive loop factor implies $k_\sigma,k_\pi\ge z_0 s$ and $k_T\ge b_0s$ for $s>0$. For $\ell_\Lambda=\log(\Lambda^2/m^2)/(16\pi^2)$, the ratios $J_\Lambda/\ell_\Lambda$ and $J_{T,\Lambda}/\ell_\Lambda$ tend to $1$ and $1/6$ uniformly on compact transfer sets. This follows by bounding $d$ above and away from zero on those sets before taking the logarithm. If the two auxiliary fields are multiplied by $\sqrt{2N\ell_\Lambda}$ and the vector by $\sqrt{4N\ell_\Lambda/3}$, their respective quadratic inverses tend to $s+4m^2$, $s$, and $s$. The normalized vector coupling to the Dirac current then tends to zero as $(4N\ell_\Lambda/3)^{-1/2}$. The same argument applies to the normalized two auxiliary couplings, with $2N\ell_\Lambda$ in place of $4N\ell_\Lambda/3$ (DS-B99n, DS-B99y).

## The first exchange after cutoff removal

<!-- CLAIMS: C-005 -->
Let $D_j(K^2)=1/k_j(K^2)$ for $j=\sigma,\pi,T$, with the common covariance factor $1/N$ suppressed. The fermion propagator before exchange is $S_0(P)=(m-i\gamma\cdot P)/(P^2+m^2)$. Normalize its self-energy by subtracting the constant and linear Taylor terms at $P=0$. Normalize the vertex by subtracting its constant Taylor term at zero incoming and outgoing momenta. The first exchange uses the matrices $I_4$, $i\gamma_5$ and $i\gamma_\mu$ for the three respective channels. After subtraction the differences of the free fermion factors in either exchange are $O(|K|^{-3})$ at large $|K|$, uniformly on bounded sets of external momenta. This follows from the second derivative bound for one line in the self-energy and from the first derivative bound for the two-line product in the vertex. The near-zero bound uses $m>0$ and $D_j(K^2)\le C/|K|^2$ from the bare positive terms. The same bound and $D_j(K^2)\to0$ for each $K^2>0$ allow dominated convergence jointly with any uniformly bounded loop cutoff tending pointwise to one. Both the momentum-dependent first self-energy and the full first off-shell vertex correction tend to zero at each finite momentum (DS-B99s, DS-B99t, DS-B99y).

<!-- CLAIMS: C-006 -->
The two-loop first screening integral uses the paired line and vertex insertions, the two overlapping vertex subtractions and the outer transfer subtraction through degree two. The absolute momentum-sector bounds require only a bounded internal tensor and the scalar covariance bound $C/K^2$. Those bounds apply also to the two fixed Yukawa matrices. They allow the same dominated limit, so this first screening correction tends to zero on the positive bare trajectory. At the stated orders the limiting Dirac inverse is $m+i\gamma\cdot P$, and the charge-stripped vertex is $i\gamma_\mu$ with vanishing extra transverse part. The vector inverse for the canonically normalized field is the free transverse inverse $s$. These statements hold at every fixed finite Euclidean transfer, with compact-transfer control in the one-exchange estimates (DS-B99v, DS-B99y).

<!-- CLAIMS: C-007 -->
For a more quantitative vertex check put $Z_{T,\Lambda}=4\ell_\Lambda/3$. On $K^2\le m\Lambda$ and for sufficiently large $\Lambda$, the positive loop in the vector inverse is bounded below by a constant times $\ell_\Lambda$ uniformly in $K$. On the complement the subtracted vertex has absolute tail $O((m\Lambda)^{-1/2})$ when using the fixed bare covariance bound. Multiplying this tail by $Z_{T,\Lambda}$ still gives a term tending to zero. It follows that the vertex multiplied by $Z_{T,\Lambda}$ converges to the corresponding first exchange computed with unit massless covariance $1/K^2$. This limit uses the reference mass $m$ and the zero-momentum vertex subtraction (DS-B99t, DS-B99y).

## Numerical checks and scope

<!-- CLAIMS: C-008 -->
For $m^2=1/4$, $z_0=b_0=1$ and $s=1$, the three canonical inverses at $\Lambda=10^{32}$ are about $2.51484936$, $1.52282270$, and $1.78763665$. Their limiting values are $2,1,1$. In the symmetric off-shell kinematics $P'=-P$ with $P^2=1$, take the difference of the Dirac traces perpendicular and parallel to $Q=P'-P$. For a direction $\mu$, the trace is $-i\operatorname{tr}(\gamma_\mu\delta\Gamma_\mu)/4$ without an index sum, with the common $1/N$ suppressed. In the gauge exchange the scaled difference at $\Lambda=10^{32}$ is approximately $-0.00855294$. The unit-massless covariance for its limiting integral gives $-0.0152768245$, independently evaluated by Rust and Wolfram. The approach is logarithmic. The trace uses the vertex normalization in which the tree term is $i\gamma_\mu$. The independent calculations also reproduce the three normalized inverse values (DS-B99t, DS-B99y).

<!-- CLAIMS: C-009 -->
![Canonical inverses along the positive bare trajectory, at fixed Euclidean transfer (DS-B99y).](sl2_positive_bare_decoupling_figure.pdf)

<!-- CLAIMS: C-010 -->
The continuum trajectory is a decoupled limit at the stated projected orders. The fixed mass is a renormalization input supplied by the independent axial coefficient. A nontrivial interacting solution with a finite charged vertex and simultaneous microscopic feedback requires dynamics beyond this positive bare trajectory (DS-B99x, DS-B99y).
