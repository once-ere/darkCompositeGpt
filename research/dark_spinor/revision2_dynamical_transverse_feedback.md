# Continuum pairing with a self-consistent projected transverse polarization

<!-- CLAIMS: C-001 -->
Consider a balanced three-dimensional gas with mass $m_f=3$, chemical potential $\mu=0.7356548841607255$, and temperature $T=0.006$. For momentum $\mathbf k\in\mathbb R^3$ put $k=|\mathbf k|$, $\xi_k=k^2/(2m_f)-\mu$, and $k_F=\sqrt{2m_f\mu}$. Define the radial function $w(k)=[1+(k^2-k_F^2)^2/4]^{-1}$. At fermionic Matsubara frequency $\omega_n=(2n+1)\pi T$, $n\in\mathbb Z$, restrict the anomalous self-energy to $w(k)\phi_n$ and the coefficient of $i\omega_n$ in the inverse propagator to $Z_n$. Here $\phi_n$ and $Z_n$ are real scalar sequences. Keep the normal dispersion $\xi_k$ fixed. Let $I_2$ be the identity and $\tau_1,\tau_3$ the Pauli matrices acting on the two-component particle and hole space. The inverse propagator is (DS-B75)
$$
G(\mathbf k,i\omega_n)^{-1}
=i\omega_n Z_n I_2-\xi_k\tau_3-w(k)\phi_n\tau_1 .
$$

<!-- CLAIMS: C-003 -->
Choose the spatial transfer $q\hat{\mathbf z}$ with $q\ge0$ and $\hat{\mathbf z}$ the unit vector along the third axis. Define $\mathbf p_\pm=\mathbf k\pm q\hat{\mathbf z}/2$ and the bosonic Matsubara frequencies $\nu_m=2\pi mT$ for $m\in\mathbb Z$. Both fermion species have unit number-probe charge. Let $n_f$ be the number density obtained by integrating $1+T\sum_{n\in\mathbb Z}\operatorname{tr}[\tau_3G(\mathbf k,i\omega_n)]$ with measure $d^3\mathbf k/(2\pi)^3$. The current insertion in the particle and hole space is $I_2$, and $k_x$ is the component of $\mathbf k$ along the first axis. The transverse polarization including the diamagnetic term is
$$
K_T(q,m)=\frac{n_f}{m_f}
+\int_{\mathbb R^3}\frac{d^3\mathbf k}{(2\pi)^3}\frac{k_x^2}{m_f^2}
 \left\{T\sum_{n\in\mathbb Z}\operatorname{tr}
 [G(\mathbf p_+,i\omega_{n+m})G(\mathbf p_-,i\omega_n)]\right\}.
$$
The Matsubara sum in braces is evaluated before unbounded momentum integration. It is computed as the analytically summed reference plus the finite sum of trace differences specified below. This order matters: at any fixed $n$, the radial integral of the individual current term is ultraviolet divergent. Let $A_T,b_T$ denote the transverse Maxwell and auxiliary amplitudes. Put $M=(q^2+\nu_m^2/4^2)/(4\pi e_d^2)$ with squared probe charge $e_d^2=0.15$, and $f_T=0.7/[1+(\nu_m/0.15)^2]$. For $M>0$ and $K_T>-(M^{-1}+f_T)^{-1}$, the centered Gaussian density of $(A_T,b_T)$ has precision matrix
$$
\mathcal M_T=\begin{pmatrix}M+K_T&K_T\\K_T&K_T+1/f_T\end{pmatrix}.
$$
The current couples to $A_T+b_T$. Define $W(q,m)=\operatorname{Var}(A_T+b_T)$, $D_T=(\mathcal M_T^{-1})_{11}$, and $v_T$ by the conditional expectation $\mathbb E[A_T+b_T\mid A_T]=v_T A_T$. The resulting expressions are
$$
W(q,m)=[(M^{-1}+f_T)^{-1}+K_T]^{-1},\qquad
v_T=(1+f_TK_T)^{-1},\qquad D_T=(M+v_TK_T)^{-1}.
$$
The reported transfer quadrature uses only points in $0<q<2k_F$, where the code checks the positivity condition. A strictly positive limit of $K_T(q,0)$ as $q\to0^+$ is sufficient for $W(q,0)$ to stay bounded at the static endpoint. The projected covariance used in the gap equation is $\overline W_m=\int_0^1 2(1-y)W(2k_F\sqrt y,m)\,dy$, where $y=q^2/(4k_F^2)$ (DS-B75, DS-B76).

<!-- CLAIMS: C-002 -->
Let $d\mu_k=k^2\,dk/(2\pi^2)$ for $k\ge0$, and put $Q_n(k)=(\omega_n Z_n)^2+\xi_k^2+w(k)^2\phi_n^2$. Define the scalar sums' coefficients by
$$
F_n=\int_0^\infty \frac{w(k)^2\phi_n}{Q_n(k)}\,d\mu_k,\qquad
H_n=\int_0^\infty \frac{w(k)^2\omega_nZ_n}{Q_n(k)}\,d\mu_k .
$$
Let $h$ be a real static pair source, $g_0$ the coefficient of the instantaneous interaction, $\lambda_T=0.042$ the coefficient of the repulsive transverse contribution, and $\phi_\infty$ the frequency-independent term in the anomalous equation. Solve the projected equations together with the covariance defined above (DS-B75)
$$
\begin{aligned}
\phi_\infty&=h+g_0T\sum_{p\in\mathbb Z}F_p,\\
\phi_n&=\phi_\infty-\lambda_T T\sum_{p\in\mathbb Z}\overline W_{|n-p|}F_p,\\
Z_n&=1+\frac{\lambda_T T}{\omega_n}
                 \sum_{p\in\mathbb Z}\overline W_{|n-p|}H_p .
\end{aligned}
$$
The value $g_0=1.128865717178$ was calibrated to give the positive gap $0.025$ at $\lambda_T=h=0$ with the unbounded radial integration domain. All subsequent comparisons hold $g_0$ fixed (DS-B75).

<!-- CLAIMS: C-004 -->
For unbounded radial integration, split the quadrature at $k_F$ and parametrize the upper half-line by $k=k_F+x/(1-x)$ with $0\le x<1$. For a fixed set of retained interacting frequency indices, the difference between the transverse polarization integrand and its reference is integrable at large momentum. Evaluate the Matsubara sums in the instantaneous and reference contributions analytically at $\phi_n=\phi_\infty$ and $Z_n=1$ for all $n$, before numerical radial and angular integration. Let $I_N=\{-N,\ldots,N-1\}$ for an integer $N>0$. For a polarization at bosonic index $m$, add the difference between the interacting and reference traces over the union of indices with $n\in I_N$ or $n+m\in I_N$. Outside this union both propagators equal their references. Use the reference propagator at fermionic indices outside $I_N$. Evaluate the retarded convolution for $-3N\le p<3N$, and sample the bosonic polarization through index $4N$. If $K_T(q,m)$ is bounded uniformly for $0<q<2k_F$ as $|m|\to\infty$, then $\overline W_m=O(|m|^{-2})$. With the reference propagator at omitted indices, $F_p=O(|p|^{-2})$ and $H_p=O(|p|^{-1})$ as $|p|\to\infty$. For a retarded summation cutoff $P$ the corresponding absolute tail bounds at fixed external index are $O(P^{-3})$ for the anomalous sum and $O(P^{-2})$ for the normal sum when the omitted propagator is replaced by the specified reference. This estimate leaves a separate error from that replacement (DS-B75).

<!-- CLAIMS: C-005 -->
At matched spatial resolution the lowest Matsubara gap ratio $\phi_0/Z_0$ changes from $0.0210913$ to $0.0209283$ as $N$ rises from 20 to 112. At $N=32$ on the separate 48-panel radial grid the ratio is $0.0212384$ at spatial cutoff 8 and $0.0212448$ on the unbounded domain. In the fine unbounded run with $N=64$, 64 radial panels per side, 16 polarization angles and 8 transfer panels, the ratio is $0.02125094$, versus $0.02127955$ for an exchange kernel frozen at the calibrated instantaneous reference. The fine residual is $1.75\times10^{-10}$ and $Z_0=1.0063853$. At spatial transfer $q=0.8$ the associated static photon propagator and vertex factor are $D_T=2.756643$ and $v_T=0.9837394$. Wolfram independently reconstructs the full projected update at the archived $N=32$ profile and finds a residual of $1.76\times10^{-10}$ (DS-B75, DS-B76).

<!-- CLAIMS: C-006 -->
With unbounded radial integration and $N=32$ with 48 radial panels per side, 12 polarization angles and 6 transfer panels, the response at $q=0.8$ and $m=0$ has $D_T=2.756558985131$ and $v_T=0.983731595242$. There the static pair-source test gives $\partial_h K_T\simeq3.4803$, $\partial_h D_T\simeq-25.5921$ and $\partial_h v_T\simeq-2.3576$. These derivatives obey $\delta D_T=-D_T^2v_T^2\delta K_T$ and $\delta v_T=-f_Tv_T^2\delta K_T$ from the two-field block. At source step $5\times10^{-6}$ the numerical residuals of the chain-rule identities are $2.85\times10^{-6}$ and $5.25\times10^{-8}$ or smaller. These derivatives are responses of the projected self-consistency equations. The full irreducible dark gauge vertex, a conserving microscopic closure with its gauge constraints, a proof of convergence of the interacting frequency windows, and real-frequency pole extraction are **NOT COMPUTED** (DS-B76).
