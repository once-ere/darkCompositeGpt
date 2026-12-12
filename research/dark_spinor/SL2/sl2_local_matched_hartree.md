# A self-consistent pair closure with two spatial matching conditions

## The Gaussian Hartree equations

<!-- CLAIMS: C-001 -->
Use the Euclidean flat amplitude and phase covariances $C_j(K)=D_j(K^2)/N$ at fixed reference mass $m>0$ and component count $N$. Here $D_j(s)=\int d\mu_j(\nu)/(s+\nu)$ for a positive measure on $[0,\infty)$ with finite total weight $S_j$. Use nonnegative coupling $\gamma$. The massless phase pole is understood away from the single point $K=0$. In a Gaussian Hartree closure, replace the quartic interaction by the quadratic response obtained by contracting one pair of its fields with the unknown Gaussian covariance. This gives a diagonal inverse correction of the form $(12v_j+4v_{j'})e^{-2\tau|\mathbf K|^2}$ times the coupling $\gamma$, with $v_j$ the heat-smoothed variances of that same covariance and $j'$ the other channel. This is an approximation to the pair equations alone (DS-B98u, DS-B97d, DS-B97i).

<!-- CLAIMS: C-002 -->
Apply both the constant and spatial kinetic matching conditions to the Hartree inverse correction using its self-consistent variances. Put $w_j=\tau v_j$, $b_j(w)=12w_j+4w_{j'}$, and $H(x)=e^{-x}-1+x$ for $x\ge0$. For positive heat time $\tau$ the equations are
$$
G_{\tau,j}(K)=
 \left[C_j(K)^{-1}+\frac{\gamma}{\tau}b_j(w)H(2\tau|\mathbf K|^2)\right]^{-1},
\qquad
w_j=\tau\int\frac{d^4K}{(2\pi)^4}e^{-2\tau|\mathbf K|^2}G_{\tau,j}(K).
$$

<!-- CLAIMS: C-003 -->
The form of $H$ gives zero constant and zero first spatial slope at the origin. The positive mass and the microscopic spinor gap are input here. The unknowns solved by this closure are the two pair variances and their momentum-dependent covariances (DS-B97d, DS-B97i).

## A contraction uniform in the heat time

<!-- CLAIMS: C-004 -->
Because $H\ge0$, the integral map takes the rectangle $0\le w_j\le S_j/(16\pi^2N)$ into itself. This uses $G_{\tau,j}\le C_j$ and the temporal integral of the positive spectral bound $C_j(K)\le S_j/(N K^2)$. For two points in that rectangle, differentiate the map with respect to the two variances. The row sum in the supremum norm is at most
$$
16\gamma\left(\frac{S_j}{N}\right)^2
 \int\frac{d^4K}{(2\pi)^4}
   \frac{e^{-2\tau|\mathbf K|^2}H(2\tau|\mathbf K|^2)}{|K|^4}
 =\frac{\gamma S_j^2}{\pi^2 N^2}(1-\log 2).
$$

<!-- CLAIMS: C-005 -->
For the equality, integrate $K_4$ to obtain $1/(4|\mathbf K|^3)$ with the factor $(2\pi)^{-1}$ included. The spatial radial measure leaves $1/(8\pi^2)$ times a $dr/r$ integral. Under $x=2\tau r^2$, the remaining integral of $e^{-x}(e^{-x}-1+x)/x$ is $1-\log 2$. Thus for $\gamma\max_j S_j^2(1-\log 2)/(\pi^2 N^2)<1$ there is a unique fixed point in the rectangle. Iteration from any point in it converges uniformly in the sense of the common contraction bound. This is a weak-coupling existence result for the stated closure (DS-B97i).

## Removing spatial heat in the solved closure

<!-- CLAIMS: C-006 -->
Rescale $p=\sqrt{\tau}K$. Then $\tau C_j(p/\sqrt\tau)^{-1}\to (N/S_j)|p|^2$ at nonzero $p$. A common integral bound is a constant times $e^{-2|\mathbf p|^2}/|p|^2$, integrable in four dimensions once the temporal direction is integrated. The limiting fixed-point map is therefore
$$
w_j\longmapsto
\int\frac{d^4p}{(2\pi)^4}
 \frac{e^{-2|\mathbf p|^2}}{a_j |p|^2+\gamma b_j(w)H(2|\mathbf p|^2)},
\qquad a_j=N/S_j .
$$

<!-- CLAIMS: C-007 -->
The same contraction bound applies. Pointwise convergence of the finite-heat map at the limiting fixed point implies convergence of the finite-heat fixed points, because their distance to that point is bounded by the map difference divided by one minus the common contraction bound. The temporal integral of the limiting map is elementary and leaves
$$
\frac{1}{4\pi^2\sqrt{a_j}}\int_0^\infty
 \frac{r^2 e^{-2r^2}\,dr}{\sqrt{a_j r^2+\gamma b_j(w)H(2r^2)}}.
$$
This supplies an independent numerical check (DS-B97i).

<!-- CLAIMS: C-008 -->
Although the scaled high-momentum variances have a nontrivial fixed point, at every fixed physical transfer $K\ne0$ the inverse shift tends to zero, since $\tau^{-1}H(2\tau|\mathbf K|^2)=O(\tau|\mathbf K|^4)$ and the variances $w_j$ are bounded. Thus $G_{\tau,j}(K)\to C_j(K)$. Also $|G_{\tau,j}-C_j|\le C_j$, so the same majorants used for the subtracted fermion inverse, off-shell vertex and the mixed screening diagram apply to a one-exchange insertion of this Hartree difference. Those increments vanish when spatial heat is removed at fixed transfer (DS-B97e, DS-B97i).

## Benchmark and scope

<!-- CLAIMS: C-009 -->
Use reference total spectral weights $S_\sigma\simeq69.39929248$, $S_\pi\simeq103.65838704$, $m=0.5$, $N=3$, and $\gamma=0.01$. The contraction bound is about $0.371190418055$. The limiting scaled fixed point is approximately $(0.128717678476,0.178805603424)$. Rust solves the full finite-heat integral map for several heat times. Wolfram integrates the temporal momentum analytically in the limiting map and solves the resulting radial equations independently (DS-B99q, DS-B97i).

<!-- CLAIMS: C-010 -->
The result controls the self-consistent sum of the selected pair contractions with twice-matched spatial response. It does not solve the fermion mass equation or incorporate dynamical feedback of screening and vertex into the Hartree inputs. Existence of a positive interacting zero-heat measure and the full SL2 coframe and link continuum remain separate issues (DS-B97h, DS-B97i).
