# Removing the spatial heat regulator in common exchange responses

## One matched pair insertion

<!-- CLAIMS: C-001 -->
In the flat Euclidean background let $m>0$ be the fixed fermion mass and $N$ the component count. The amplitude, phase and transverse vector scalar reference functions are $D_j(s)=\int d\mu_j(\nu)/(s+\nu)$, with labels $j=\sigma,\pi,T$, positive measure in squared spectral mass $\nu$, and finite total weight $S_j$. Use $D_j/N$ for the boson covariance. Let $\delta c_j(K)$ be the first variation of the amplitude or phase covariance under the spatially smoothed quartic, after either matching its constant inverse response or matching both the constant and the spatial slope. These two choices give, respectively, the pointwise zero-heat pair-line limits
$$
\delta c_j(K)\ \longrightarrow\
  2\beta_j^*|\mathbf K|^2[D_j(K^2)/N]^2
\quad\text{or}\quad 0,\qquad
\beta_j^*=\frac{12 S_j+4 S_{j'}}{16\pi^2 N}.
$$

<!-- CLAIMS: C-002 -->
The other pair channel is labeled $j'$. Both prescriptions have a common bound proportional to $1/K^2$ on the variation, uniform as the heat time tends to zero. These are perturbative covariances in the sense of derivatives at zero quartic coupling (DS-B97d, DS-B97e).

## Momentum subtraction for the off-shell fermion and current

<!-- CLAIMS: C-003 -->
Use Hermitian Euclidean Dirac matrices with $\{\gamma_\mu,\gamma_\nu\}=2\delta_{\mu\nu}I$, let $\gamma_5$ be their ordered product, and put $S(P)=(m-i\gamma\cdot P)/(m^2+P^2)$, $M_\sigma=I$, $M_\pi=i\gamma_5$. Write $S_K=S(-K)$. The first variation of the one-exchange inverse, with its value and full momentum derivative subtracted at $P=0$, is
$$
\delta F_R(P)=-\sum_j\int\frac{d^4K}{(2\pi)^4}\delta c_j(K)\,
  M_j[S(P-K)-S_K+S_K i\gamma\cdot P S_K]M_j .
$$

<!-- CLAIMS: C-004 -->
For a unit current with incoming and outgoing momenta $P,P'$ the corresponding subtraction of the value at $P=P'=0$ gives
$$
\delta\Gamma_{\mu,R}(P',P)=
\sum_j\int\frac{d^4K}{(2\pi)^4}\delta c_j(K)\,
M_j[S(P'-K)i\gamma_\mu S(P-K)-S_K i\gamma_\mu S_K]M_j .
$$

<!-- CLAIMS: C-005 -->
The linear inverse subtraction includes each spatial and temporal component, since at finite smoothing there is no Euclidean rotation relating them. At fixed momenta the brackets decay as $O(|K|^{-3})$ at infinity. The inverse uses the second Taylor remainder, and the vertex uses the first difference of its product. Both brackets are bounded near zero by the positive fermion mass. The common covariance bound then gives an integrable majorant at every fixed external transfer. With $Q=P'-P$ the Ward identity follows by contraction inside the integral:
$$
Q_\mu\delta\Gamma_{\mu,R}(P',P)=\delta F_R(P')-\delta F_R(P).
$$

<!-- CLAIMS: C-006 -->
The subtraction terms match because the contraction of the vertex subtraction is $-S_K i\gamma\cdot Q S_K$. The matrix integral includes transverse components in addition to the Ward contraction (DS-B98a, DS-B98v, DS-B97e).

## The mixed screening contribution in the same scheme

<!-- CLAIMS: C-007 -->
Let $T(Q,K)$ be the Euclidean amplitude–two-vector triangle per component and $P_Q$ the projector onto vectors perpendicular to nonzero $Q$. Keep the triangle and vector line fixed. The averaged transverse derivative of the mixed contribution to the inverse vector covariance per component is
$$
-\int\frac{d^4K}{(2\pi)^4}\,
 \delta c_\sigma(Q+K)D_T(K^2)
 \frac{\operatorname{tr}[P_Q T(Q,K)P_K T(Q,K)^\mathsf T]}{3}.
$$

<!-- CLAIMS: C-008 -->
For the matrix response the last factor is replaced by $P_QT P_K T^\mathsf T P_Q$. At a generic transfer the chosen spatial frame permits distinct transverse eigenvalues. At fixed $Q$, the triangle is smooth and at large $K$ is bounded by a constant times $(1+\log |K|)/|K|$. The common radial majorant in the ultraviolet is therefore proportional to $(1+\log |K|)^2/|K|^3$. The amplitude threshold makes $\delta c_\sigma$ bounded near $Q+K=0$, while the vector pole at $K=0$ is at most $1/K^2$. Thus the screening derivative of this diagram has a cutoff-free zero-heat limit at every finite transfer, with a continuous value zero at $Q=0$ by the massive triangle's zero-transfer Ward bound (DS-B98f, DS-B98w, DS-B97e).

<!-- CLAIMS: C-009 -->
Dominated convergence applies jointly to heat removal and to any bounded loop cutoff tending pointwise to one. The bounds may be taken uniformly on bounded external-momentum sets. This gives a common cutoff limit for the three responses with the same pair-line limits. Under constant matching the remaining pair insertion is nonnegative and the mixed screening contribution is nonpositive. Matching the spatial kinetic term as well sends all three specified feedback corrections to zero at this order. The latter statement concerns an increment around the prescribed response and mass (DS-B97d, DS-B97e).

## Temporal benchmark and scope

<!-- CLAIMS: C-010 -->
For $m=0.5$, $N=3$, and $P'=-P=e_4/2$ so $Q=e_4$, use the positive reference spectra. In the numerical projection the scalar inverse is $\operatorname{tr}\delta F_R(P')/4$, the Dirac vertex traces are $-i\operatorname{tr}(\gamma_\mu\delta\Gamma_{\mu,R})/4$ with $\mu=1,4$, and the transverse bivector is $-\operatorname{tr}(\gamma_4\gamma_1\delta\Gamma_{1,R})/4$. With constant matching, the full radial calculation gives approximately $-2.282257,-12.161841,-3.406324,-10.220890$ for these four fermionic quantities and $-0.242502$ for the mixed screening term. Rust evaluates the whole domain. The independent Wolfram calculation checks all five projections on $|K|<2$ using original numerators. These are fixed-order derivatives, with the dressed coupled equations and their existence at finite interaction still open (DS-B99q, DS-B97e).

<!-- CLAIMS: C-011 -->
For reproduction use $\ell=\log(\nu/(4m^2))$, $\beta=\sqrt{1-e^{-\ell}}$, $L=\ell+2\log(1+\beta)$, $R_0=(-2+\beta L)/(8\pi^2)$, and $v=\beta-\beta^3/3$. The continuous densities in $d\ell$ are $I_j/[\pi(R_j^2+I_j^2)]$, with $(R_\sigma,R_\pi,R_T)=(.02-.05e^{-\ell}-\beta^2R_0,.02-R_0,.01-[-16/9+2\beta^2/3+vL]/(8\pi^2))$ and $(I_\sigma,I_\pi,I_T)=(\beta^3,\beta,v)/(8\pi)$. The phase and vector masses at $\nu=0$ have weights $50$ and $100$, respectively (DS-B99q, DS-B97e).
