# Subtracted screening at first transverse exchange

## The three current-loop insertions

<!-- CLAIMS: C-001 -->
Use a fixed flat Euclidean Dirac saddle with mass $m>0$. The Dirac generators $v_\mu=i\gamma_\mu$ satisfy $v_\alpha v_\beta+v_\beta v_\alpha=-2\delta_{\alpha\beta}I_4$. Put $v_P=\sum_\mu P_\mu v_\mu$ and $S(P)=(m-v_P)/(P^2+m^2)$. The prescribed scalar internal gauge covariance is $P_T^+(K^2)=\int d\mu(\nu)/(K^2+\nu)$ from the positive spectral prescription. Its total spectral mass $M=\int d\mu$ is finite and positive. Thus $0<P_T^+(K^2)\le M/K^2$. Define the matrix contraction $\mathcal T_K(X)=\sum_{\alpha,\beta}(\delta_{\alpha\beta}-K_\alpha K_\beta/K^2)v_\alpha Xv_\beta$. These definitions suppress the common exchange factor from the number of Dirac components. Use the current trace convention with the leading trace $\operatorname{tr}(v_\mu S_+v_\nu S_-)$ (DS-B99q, DS-B99s, DS-B99t, DS-B99v).

<!-- CLAIMS: C-002 -->
For external transfer $Q$, put $P_\pm=P\pm Q/2$, $L=P-K$, $S_\pm=S(P_\pm)$ and $Z=S(-K)$. The subtracted self-energy at fixed exchange momentum $K$ and the corresponding first line change are
$\Sigma_R(P,K)=-\mathcal T_K[S(P-K)-Z+Zv_PZ]$ and
$D_R(P,K)=-S(P)\Sigma_R(P,K)S(P)$.
The linear and constant terms cancel the Taylor polynomial at $P=0$. The two line insertions in the trace are $\operatorname{tr}(v_\mu D_R(P_+,K)v_\nu S_-)$ and $\operatorname{tr}(v_\mu S_+v_\nu D_R(P_-,K))$. The exchange factor $P_T^+(K^2)$ multiplies every term after forming the trace (DS-B99s, DS-B99v).

<!-- CLAIMS: C-003 -->
Write $w_\nu(L,Q)=S(L+Q/2)v_\nu S(L-Q/2)$ and $u_\mu(P,Q)=S_-v_\mu S_+$. At one external vertex the subdivision subtraction replaces $w_\nu(L,Q)$ by $w_\nu(L,Q)-w_\nu(-K,0)$. At the other vertex the low momentum is $L$, so the analogous subtraction replaces $u_\mu(P,Q)$ by its value at $P=K,Q=0$ in the corresponding counterterm. These two subgraphs share the exchange line. They are overlapping subgraphs, which enter the Taylor forest formula individually and cannot be multiplied as disjoint subtractions. The prepared vertex term is the trace of (DS-B99t, DS-B99v).

<!-- CLAIMS: C-004 -->
$$
 \mathcal T_K[w_\nu(L,Q)]u_\mu(P,Q)
 -\mathcal T_K[w_\nu(-K,0)]u_\mu(P,Q)
 -\mathcal T_K[w_\nu(L,Q)]u_\mu(K,0).
$$

<!-- CLAIMS: C-005 -->
Use the outer subtraction $\mathcal R_Q=1-T_Q^2$ on the sum of the prepared vertex and the two line insertions, where $T_Q^j$ is the Taylor polynomial through total degree $j$ at transfer zero with $P,K$ fixed. The fermion box subgraph at fixed exchange momentum has Taylor degree zero and its subtraction is independent of $Q$, so it is already removed by $\mathcal R_Q$. The finite screening correction is the integral of the prepared, outer-subtracted sum times $P_T^+(K^2)$, with measure $d^4P\,d^4K/(2\pi)^8$. This prescribes the zero-transfer transverse inverse-slope matching for the correction (DS-B99v).

## Direct joint cutoff bound

<!-- CLAIMS: C-006 -->
To prove integrability after the outer subtraction, take three transfer derivatives in its integral Taylor remainder. Denote $p=1+|P|$, $\ell=1+|L|$, and $k=1+|K|$. On compact external transfer sets, a product of two free lines separated by a current has derivatives of order $j$ bounded by a constant times $p^{-2-j}$, or $\ell^{-2-j}$ for the inner pair. These estimates follow from the massive rational free line and hold also for bounded momenta (DS-B99v).

<!-- CLAIMS: C-007 -->
In the vertex sector $|K|\ge2|P|$ with large $K$, the difference $w_\nu(L,Q)-w_\nu(-K,0)$ gains a bound $O(p/k^3)$. Its first three transfer derivatives are $O(k^{-2-j})$ for $j\ge1$. Multiplying the outer pair and the gauge factor, the three-derivative integrand in this group is bounded by a constant times $p^{-4}k^{-5}+p^{-3}k^{-6}+p^{-2}k^{-7}$. The remaining counterterm in that sector has bound $O(k^{-9})$. Integrating $P$ up to a constant times $K$ gives a bound $O(k^{-5}(1+\log k))$ before the $K$ integration. The sector $|K|\ge2|L|$ has the same bound with roles reversed, using the other subtraction. In the remaining sector, $P,L$ are comparable and $K=O(p)$. The original pair product gives $O(p^{-7}|K|^{-2})$ and the two subtraction terms give $O(p^{-5}|K|^{-2}k^{-2})$. Integrating $K$ first gives $O(p^{-5}(1+\log p))$, integrable in the remaining momentum. In bounded regions the only possible singular weight is $|K|^{-2}$, which is locally integrable in four dimensions (DS-B99q, DS-B99v).

<!-- CLAIMS: C-008 -->
For a line insertion, the absolute $K$ integral of the self-energy Taylor remainder differentiated $j$ times in $P$ is bounded by $O(p^{1-j}(1+\log p))$ for $0\le j\le3$. For $|K|>2|P|$, Taylor bounds before integrating $K$ give $O(p^{2-j}|K|^{-3})$ for $j\le2$ and $O(|K|^{-4})$ for $j=3$, before the gauge factor. For $|K|\le2|P|$, the free-line derivative decays as $(1+|P-K|)^{-1-j}$. Split near $K=0$ and $K=P$, and bound the subtracted free line and its derivative at $-K$ with their corresponding powers. The resulting integrals give the stated bound, including the logarithms when one radial integral is critical. Multiplying by three outer free lines and distributing the three transfer derivatives gives $O(p^{-5}(1+\log p))$. This proves absolute convergence after the outer subtraction; uniformly bounded loop multipliers tending pointwise to one and upper spectral cutoffs tending to infinity can be removed jointly by domination using $M/|K|^2$ (DS-B99s, DS-B99v).

## Ward identity and the overlapping ultraviolet region

<!-- CLAIMS: C-009 -->
At fixed $K$ the free identity $S(L+Q/2)v_Q S(L-Q/2)=S(L-Q/2)-S(L+Q/2)$ gives the subtracted vertex contraction $\Sigma_R(P_+,K)-\Sigma_R(P_-,K)$. The two prepared line terms and that vertex term then contract to $\operatorname{tr}[v_\mu(D_R(P_-,K)-D_R(P_+,K))]$. The opposite vertex counterterm contracts to the same type of shift difference, with the fixed matrix $\mathcal T_K[S(K)v_\mu S(K)]$ and free lines at $L\pm Q/2$. Since $Q_\nu \mathcal R_Q$ acts as $1-T_Q^3$ on the contracted expression, both differences reduce to fourth momentum derivatives in their Taylor remainder. At fixed $K$ these fourth derivatives are integrable in $P$. Their integrals vanish by integration at infinity, since the third derivatives decay at least as $|P|^{-4}$ there. The established absolute convergence then permits integration in $K$. Thus the transverse scalar coefficient of this fixed-order polarization is defined at every finite Euclidean transfer and its inverse-slope correction at zero vanishes (DS-B99t, DS-B99v).

<!-- CLAIMS: C-010 -->
A replay with $m=1/2$ holds $L=(0.3,-0.2,0.1,0.15)$ fixed, takes $Q=(0.8,0.4,0.1,-0.3)$ and sets $K=r(0.5,-0.2,0.4,0.3)$. For the vertex trace with both current indices equal to one, Rust and Wolfram compute its Taylor coefficients through degree two. Without the opposite vertex subtraction, the outer-subtracted trace times $r^2$, before the scalar exchange factor, tends to $1.236519604061$. This coefficient follows from replacing the two hard outer fermion lines by their leading $1/r$ terms. At $r=512$ the scaled trace is $1.204380473426$ with one subtraction and $-0.001341521986$ with both. The nonzero one-subtraction coefficient persists on an open set and yields a logarithmically nonintegrable absolute tail because $K^2P_T^+(K^2)\to M>0$. Both languages also check the contraction of the two line terms with the subtracted vertex at a noncollinear point (DS-B99q, DS-B99v).

<!-- CLAIMS: C-011 -->
![Hard-momentum scaling of the vertex trace with one or two proper vertex subtractions (DS-B99v).](sl2_spectral_screening_forest_figure.pdf)

<!-- CLAIMS: C-012 -->
The screening integral is a first-order result with fixed spectral exchange and internal mass. The numerical replays check the integrand and its ultraviolet asymptote. Numerical evaluation of the complete two-loop form factor and its self-consistent feedback into the propagators and vertex remain unresolved (DS-B99q, DS-B99v).
