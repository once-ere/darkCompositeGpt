# Elementary Wilson traces under spacelike refinement

## Geometry and normalization

<!-- CLAIMS: C-001 -->
Take the four-dimensional unit torus with mesh spacing $h$, spacelike-conditioned site coframes, and independent positively damped fine links in $\mathrm{SL}(2,\mathbb C)$. Write $\delta_h$ for coframe damping and $\epsilon_h$ for link damping, with both tending to zero. Denote the positive product expectation by $\mathbb E_0$. The centered curvature and volume phase is $S_h$, with curvature parameter $\kappa_h=\bar\kappa/(\delta_h\epsilon_h^4)$ for fixed positive $\bar\kappa$ and cosmological parameter $h^2\zeta_h\to z\in\mathbb R$. Its normalized complex expectation is $\mathbb E_hF=\mathbb E_0[F e^{iS_h}]/Z_h$, where $Z_h=\mathbb E_0e^{iS_h}$ has a nonzero limit. The marginal on any four distinct links has total variation distance $O(h^2)$ from its positive product reference. This distance is the supremum of the absolute difference of expectations over functions bounded in modulus by one (DS-B97b, DS-B97j).

<!-- CLAIMS: C-002 -->
An elementary plaquette is the oriented boundary of a square of side $h$ in two coordinate directions. Use the convention that $U_{ij}$ maps spinor components at site $j$ to components at $i$. Let $P_h$ be the product of four oriented links around an elementary plaquette based at a site $i$, using the inverse when the path reverses the stored orientation. Its Wilson trace in the defining two-dimensional representation is $\operatorname{tr}P_h$. A site change of frame $g_i$ sends $U_{ij}$ to $g_iU_{ij}g_j^{-1}$ and sends $P_h$ to $g_iP_hg_i^{-1}$. The trace is invariant even when the probability prescription for links uses damping (DS-B97k).

## Limiting distribution

<!-- CLAIMS: C-003 -->
For a single positively damped link $U$ the scaled matrix $\sqrt{\epsilon_h}U$ converges in distribution to $\sqrt{2Y}\,uv^\dagger$. Here $Y$ has density $y e^{-y}$ on $y>0$, and $u,v$ are independent uniform unit vectors in $\mathbb C^2$, independent of $Y$. The rank-one form follows by keeping the large diagonal entry in the Cartan decomposition. Bi-invariance under the compact group gives the two uniform vectors. An inverse link has the same positive-reference distribution because the radial damping and Haar measure are invariant under inversion. The four oriented links on the plaquette use distinct coordinates and therefore have independent limits under the reference (DS-B97j, DS-B97k).

<!-- CLAIMS: C-004 -->
The trace of the product of the four limiting rank-one matrices is the product of the four factors $\sqrt{2Y_j}$ and the four scalar pairings $v_j^\dagger u_{j+1}$, with indices read cyclically. Each pairing uses two spinors that occur in no other pairing. The four squared moduli $J_j=|v_j^\dagger u_{j+1}|^2$ are independent, each uniform on $[0,1]$. To see the uniform law, rotate one spinor to the first coordinate vector and sample the other by normalizing a pair of independent standard complex Gaussian variables. Their squared moduli are independent rate-one exponentials, and the ratio of the first to their sum is uniform. Each independent product $Y_jJ_j$ has density $\int_x^\infty y e^{-y}\,dy/y=e^{-x}$ for $x>0$ (DS-B97k).

<!-- CLAIMS: C-005 -->
It follows that $\epsilon_h^4|\operatorname{tr}P_h|^2$ converges in distribution under the reference to
$$
T=16\prod_{j=1}^4 E_j,\qquad E_j\ \text{independent with density }e^{-x}\text{ on }x>0 .
$$
The local total variation bound transfers this convergence to expectations of bounded continuous functions under the normalized complex phase. The limiting first and second moments of $T$ are $16$ and $4096$, since $\mathbb E[T^p]=16^p\Gamma(1+p)^4$ for real $p\ge0$. The corresponding scaled moments converge under the normalized phase as well. The product bound $|\epsilon_h^2\operatorname{tr}P_h|\le\prod_{j=1}^4\|\sqrt{\epsilon_h}U_j\|_F$, with $\|\cdot\|_F$ the Frobenius norm, gives uniform higher positive-reference moments from the Cartan density. The complex law is bounded in absolute variation by the reference divided by $|Z_h|$. Truncating at a large fixed value and then using total variation on the bounded test proves moment convergence (DS-B97j, DS-B97k).

<!-- CLAIMS: C-006 -->
For a finite-damping check let $Y_\epsilon=\epsilon\cosh r$, where $r$ is the Cartan radial coordinate. Under the positive reference at common damping $\epsilon$, writing $W=\sqrt{\epsilon}U$ gives $\mathbb E_0[W_{ab}\overline{W_{cd}}]=(\mathbb E_0\|W\|_F^2/4)\delta_{ac}\delta_{bd}$ by compact bi-invariance. Contracting four such tensors in the trace and its conjugate leaves four free indices, each taking two values. Since $\|W\|_F^2=2Y_\epsilon$, the finite-damping reference mean of the scaled squared trace is $(\mathbb E_0Y_\epsilon)^4$. At damping $0.01$ it is approximately $16.015117281512$. The limiting survival probabilities at thresholds $1$, $16$, and $100$ are approximately $0.6076328304$, $0.1829460257$, and $0.0325239560$ (DS-B97k).

## Consequence for the continuum construction

<!-- CLAIMS: C-007 -->
For every finite $M$, the positive-reference probability of $|\operatorname{tr}P_h|\le M$ tends to zero. The event has $\epsilon_h^4|\operatorname{tr}P_h|^2\le\epsilon_h^4M^2$, and the limit $T$ has no mass at zero. The absolute variation of the phase-normalized trace marginal on the same event is bounded by its reference probability divided by $|Z_h|$ and hence tends to zero. Thus the unscaled elementary trace has no tight limit, even as a gauge-invariant observable. For a smooth continuum connection a shrinking coordinate square instead has holonomy $I+O(h^2)$ in a smooth local frame and trace tending to two. The normalized spacelike phase in the scaling above therefore cannot itself supply that elementary continuum holonomy. This calculation leaves continuum constructions based on different interacting measures, renormalized Wilson observables, or coarse transports open (DS-B97k).
