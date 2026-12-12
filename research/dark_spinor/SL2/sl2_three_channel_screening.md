# A conserving first screening integral for all three exchanges

## Use the same inverse and vertex in the loop

<!-- CLAIMS: C-001 -->
Work in four real Euclidean momentum dimensions with Dirac matrices $\gamma_\mu$ satisfying $\{\gamma_\mu,\gamma_\nu\}=2\delta_{\mu\nu}I_4$. Put $v_\mu=i\gamma_\mu$ and $S(P)=(m-\sum_\mu v_\mu P_\mu)/(m^2+P^2)$ for the fixed positive internal mass $m$. In the amplitude, phase and vector channels, respectively, use the linear maps
$\mathcal M_\sigma(X)=X$, $\mathcal M_\pi(X)=(i\gamma_5)X(i\gamma_5)$ and $\mathcal M_T(X)=\sum_{\alpha,\beta}(\delta_{\alpha\beta}-K_\alpha K_\beta/K^2)v_\alpha X v_\beta$ at exchange momentum $K$. Use their corresponding prescribed positive spectral covariances $D_j(K^2)=\int d\mu_j(\nu)/(K^2+\nu)$, with $M_j=\int d\mu_j<\infty$. These are the same covariances and matrices as in the first-order inverse and off-shell vertex. The common exchange factor from the number of Dirac components is suppressed (DS-B99q, DS-B99z, DS-B98a, DS-B98b).

<!-- CLAIMS: C-002 -->
Let $P_\pm=P\pm Q/2$ for probe transfer $Q$, $L=P-K$, $S_\pm=S(P_\pm)$, $Z=S(-K)$ and $v_P=\sum_\mu v_\mu P_\mu$. For each channel define the inverse insertion $\Sigma_{j,R}(P,K)=-\mathcal M_j[S(P-K)-Z+Zv_PZ]$. The Taylor polynomial of degree one in $P$ is subtracted inside this expression. The corresponding line change is $\delta S_j(P,K)=-S(P)\Sigma_{j,R}(P,K)S(P)$. Define $w_\nu(L,Q)=S(L+Q/2)v_\nu S(L-Q/2)$ and $u_\mu(P,Q)=S_-v_\mu S_+$. The prepared current-loop tensor $F_{j,\mu\nu}$ in the trace convention is (DS-B99v, DS-B99z, DS-B98a, DS-B98b).

<!-- CLAIMS: C-003 -->
$$
\begin{aligned}
 F_{j,\mu\nu}={}&
 \operatorname{tr}\!\left[v_\mu\delta S_j(P_+,K)v_\nu S_-
             +v_\mu S_+v_\nu\delta S_j(P_-,K)\right]\\
 &+\operatorname{tr}\!\left[\mathcal M_j(w_\nu(L,Q)-w_\nu(-K,0))u_\mu(P,Q)
             -\mathcal M_j(w_\nu(L,Q))u_\mu(K,0)\right].
\end{aligned}
$$

<!-- CLAIMS: C-004 -->
The two vertex subgraphs share the exchange line. Each must receive its constant Taylor subtraction at zero momenta entering that subgraph. At the opposite vertex the low fermion momentum is $L$, so $P=K$ is the correct point for its remaining pair. Cyclicity and the symmetry of the transverse tensor give $\operatorname{tr}[\mathcal M_j(X)Y]=\operatorname{tr}[X\mathcal M_j(Y)]$, which identifies the opposite vertex insertion. The overlapping subgraphs contribute separate Taylor terms. Apply $R_Q=1-T_Q^2$, where $T_Q^2$ takes the Taylor polynomial in transfer $Q$ through degree two at zero with $P,K$ fixed. Integrate $\sum_j D_j(K^2)R_Q F_{j,\mu\nu}$ with measure $d^4P\,d^4K/(2\pi)^8$. The box subtraction independent of $Q$ is already removed by $R_Q$ (DS-B99v, DS-B98b).

## Removing both loop and spectral cutoffs

<!-- CLAIMS: C-005 -->
For a direct bound, use three transfer derivatives in the remainder of $R_Q$. On bounded transfer sets, with $p=1+|P|$, $\ell=1+|L|$, $k=1+|K|$, the $d$-th derivatives of a two-line pair cost $p^{-2-d}$ or $\ell^{-2-d}$. All the maps $\mathcal M_j$ are bounded in matrix norm uniformly for $K\ne0$. When $|K|\ge2|P|$ at large $K$, the first subtracted pair has size $O(p/k^3)$ and its nonzero-order derivatives have bounds $O(k^{-2-d})$. Together with the other pair and $D_j(K^2)\le M_j/|K|^2$, this gives the sum $O(p^{-4}k^{-5}+p^{-3}k^{-6}+p^{-2}k^{-7})$. The other counterterm in this sector is $O(k^{-9})$. After integrating $P$ the resulting bound is $O(k^{-5}(1+\log k))$. The sector $|K|\ge2|L|$ is symmetric with the roles reversed and needs the opposite subtraction. In the remaining large-momentum sector $P,L$ are comparable and $K=O(p)$, giving an integrated $K$ bound $O(p^{-5}(1+\log p))$. At bounded momenta the possible $|K|^{-2}$ weight is locally integrable in four dimensions (DS-B99v, DS-B98b).

<!-- CLAIMS: C-006 -->
For the line terms, integrate the absolute $K$ bound after taking derivatives of order $d\le3$ in $P$ of the Taylor-subtracted self-energy before its two outside propagators. Its bound is $O(p^{1-d}(1+\log p))$. For $|K|>2|P|$ and large $K$, use the free-line Taylor remainder of order two before the factor $D_j$. For $|K|\le2|P|$, split the direct free-line term near $K=P$ and use the explicit subtracted terms at $K=0$, where the mass keeps them bounded. Three outer lines and a total of three transfer derivatives give $O(p^{-5}(1+\log p))$ after $K$ integration. These estimates establish joint removal of loop multipliers uniformly bounded and tending pointwise to one and of upper spectral mass truncations. They give a finite first screening tensor at every finite Euclidean transfer (DS-B99v, DS-B98b).

## Ward check and the hard exchange region

<!-- CLAIMS: C-007 -->
Before integrating $K$ the identity $S(L+Q/2)v_Q S(L-Q/2)=S(L-Q/2)-S(L+Q/2)$, with $v_Q=\sum_\mu v_\mu Q_\mu$, contracts the two line terms and the matched vertex to $\operatorname{tr}[v_\mu(\delta S_j(P_-,K)-\delta S_j(P_+,K))]$. The opposite vertex subtraction contracts to a difference of free lines shifted about $L$ against a fixed matrix. Multiplication by $Q_\nu$ takes the degree-two subtraction into degree three on these differences. Their fourth-derivative remainders have zero $P$ integral at fixed $K$ by translation and the vanishing boundary term at infinity. Absolute convergence allows the $K$ integration afterward. Rotational invariance and the vanishing contraction give the tensor form $(Q^2\delta_{\mu\nu}-Q_\mu Q_\nu)$ times a scalar function. Its correction to the inverse slope is zero at $Q^2=0$ under this subtraction, since the tensor Taylor remainder is $O(|Q|^3)$ (DS-B99v, DS-B98a, DS-B98b).

<!-- CLAIMS: C-008 -->
For a hard exchange test set $m=1/2$, $L=(0.3,-0.2,0.1,0.15)$, $Q=(0.8,0.4,0.1,-0.3)$, $K=r(0.5,-0.2,0.4,0.3)$, and select both current indices along the first coordinate. If just one proper vertex subtraction is used, the vertex trace times $r^2$ tends in the three channels to approximately $-0.413220481614$, $-0.413220481614$ and $1.236519604061$ before multiplying by the scalar covariances. The coefficient of the combined $r^{-4}$ tail after including the covariances is approximately $263.467126678$, because $K^2D_j(K^2)\to M_j$. The nonzero leading coefficient persists on a neighborhood of $L$ and an angular cone for $K$. The translation $P=L+K$ preserves $d^4P\,d^4K=d^4L\,d^4K$. The absolute radial integral in that region therefore contains a divergent integral proportional to $\int^\infty dr/r$ when one subtraction is missing. With both subtractions the $r^4$-scaled combined integrand decays on this ray. Rust and Wolfram check the matrix expressions, including the exact transfer Taylor coefficients through degree two and the current contraction. The figure shows a ray diagnostic using the limiting scalar weight $M_j/K^2$ in each channel (DS-B99q, DS-B98b).

<!-- CLAIMS: C-009 -->
![Hard-exchange ray of the common screening integrand with the limiting weights (DS-B98b).](sl2_three_channel_screening_figure.pdf)

<!-- CLAIMS: C-010 -->
The resulting conserving screening integral uses precisely the same internal spectra as the first inverse and off-shell vertex. The replay tests the integrand and its subtractions, while numerical evaluation of the full two-loop response and feedback into the spectra remain open (DS-B99z, DS-B98a, DS-B98b).
