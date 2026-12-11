# Continuum pairing with dynamical transverse feedback

<!-- CLAIMS: C-001 -->
Use a balanced three-dimensional gas with mass $m_f=3$, chemical potential $\mu=0.7356548841607255$ and temperature $T=0.006$. Let $\xi_k=k^2/(2m_f)-\mu$, $k_F=\sqrt{2m_f\mu}$ and $w(k)=[1+(k^2-k_F^2)^2/4]^{-1}$. Assume a rank-one pairing form factor $w$, fixed normal dispersion, equal unit number charges, and a transverse identity current in Nambu space. Retain the anomalous frequency profile $\phi_n$ and the normal frequency dressing $Z_n$. The projected model uses $G(k,i\omega_n)^{-1}=i\omega_n Z_n I-\xi_k\tau_3-w(k)\phi_n\tau_1$, where $\omega_n=(2n+1)\pi T$, $I$ is the two-component identity and $\tau_1,\tau_3$ are Pauli matrices. This model replaces the general momentum-dependent self-energy by its specified projections (DS-B75).

<!-- CLAIMS: C-002 -->
Let $d\mu_k=k^2dk/(2\pi^2)$ and $Q_n(k)=(\omega_n Z_n)^2+\xi_k^2+w(k)^2\phi_n^2$. Define $F_n=\int d\mu_k\,w^2\phi_n/Q_n$ and $H_n=\int d\mu_k\,w^2\omega_n Z_n/Q_n$. For a real static pair source $h$ the equations are
$$
\begin{aligned}
\phi_\infty&=h+g_0T\sum_{p\in\mathbb Z}F_p,\\
\phi_n&=\phi_\infty-\lambda_T T\sum_{p\in\mathbb Z}\overline W_{|n-p|} F_p,\\
Z_n&=1+\frac{\lambda_T T}{\omega_n}\sum_{p\in\mathbb Z}\overline W_{|n-p|}H_p .
\end{aligned}
$$
The repulsive transverse coefficient is $\lambda_T=0.042$. Calibrate the instantaneous coupling $g_0=1.128865717178$ by the positive gap $0.025$ at $\lambda_T=h=0$ on an unbounded radial calibration grid. Keep that $g_0$ fixed in every feedback and cutoff run. The sign of the transverse interaction and the rank-one form factor are input to this closure (DS-B75).

<!-- CLAIMS: C-003 -->
For transfer vector $q\hat z$ and boson frequency $\nu_m=2\pi mT$, use $p_\pm=k\pm(q/2)\hat z$. Let $n_f$ be the number density computed from $1+T\sum_n\operatorname{tr}(\tau_3G)$ under the $d^3k/(2\pi)^3$ measure. The transverse ring plus the diamagnetic term is
$$
K_T(q,m)=\frac{n_f}{m_f}
 +T\sum_n\int\frac{d^3k}{(2\pi)^3}\frac{k_x^2}{m_f^2}
  \operatorname{tr}[G(p_+,i\omega_{n+m})G(p_-,i\omega_n)] .
$$
The ring uses the dressed profiles and the projected identity insertion. For Maxwell field $A_T$ and auxiliary field $b_T$, use the Gaussian inverse block with entries $M+K_T$, $K_T$, $K_T$, and $K_T+1/f_T$ in row order, where $M=(q^2+\nu_m^2/4^2)/(4\pi e_d^2)$, $e_d^2=0.15$, and $f_T=0.7/[1+(\nu_m/0.15)^2]$. The full current covariance in this block, the transverse vertex factor with respect to $A_T$, and its screened propagator are
$$
W=[(M^{-1}+f_T)^{-1}+K_T]^{-1},\qquad
v_T=(1+f_T K_T)^{-1},\qquad D_T=(M+v_T K_T)^{-1}.
$$
Here the fermion current couples to $A_T+b_T$. For $y=q^2/(4k_F^2)$ the gap equations use $\overline W_m=\int_0^1 2(1-y) W(2k_F\sqrt y,m),dy$. They are solved together with the ring and covariance so screening and the two-field vertex update as $\phi_n$ and $Z_n$ change (DS-B75, DS-B76).

<!-- CLAIMS: C-004 -->
For the spatial cutoff, split radial quadrature at $k_F$ and map the upper half-line by $k=k_F+x/(1-x)$. At fixed interacting frequency window the reference-subtracted current loop has an integrable large-momentum tail. The instantaneous frequency sum and ring use an analytically summed reference with $\phi=\phi_\infty$, $Z=1$. Add the interacting differences on nonperiodic frequency indices. Outside the interacting window of $N$ positive fermion indices and their mirrors, use the reference. Evaluate the retarded convolution through $3N$ positive indices and their mirrors, and sample the bosonic polarization through index $4N$. For fixed external index, bounded ultraviolet $K_T$ gives $W=O(|m|^{-2})$ at large transfer. The completed $F_p$ and $H_p$ fall as $|p|^{-2}$ and $|p|^{-1}$, respectively. For a retarded summation cutoff $P$ the corresponding absolute tail bounds at fixed external index are $O(P^{-3})$ for the anomalous sum and $O(P^{-2})$ for the normal sum when the completed tail is used. It leaves an independent error from the interacting reference replacement (DS-B75).

<!-- CLAIMS: C-005 -->
At matched spatial resolution the lowest Matsubara gap ratio $\phi_0/Z_0$ changes from $0.0210913$ to $0.0209283$ as $N$ rises from 20 to 112. At $N=32$ on the separate 48-panel radial grid the ratio is $0.0212384$ at spatial cutoff 8 and $0.0212448$ on the unbounded domain. In the fine unbounded run with $N=64$, 64 radial panels per side, 16 polarization angles and 8 transfer panels, the ratio is $0.02125094$, versus $0.02127955$ for an exchange kernel frozen at the calibrated instantaneous reference. The fine residual is $1.75\times10^{-10}$ and $Z_0=1.0063853$. At control transfer $q=0.8$ the associated static photon propagator and vertex factor are $D_T=2.756643$ and $v_T=0.9837394$. Wolfram independently reconstructs the full projected update at the archived $N=32$ profile and finds a residual of $1.76\times10^{-10}$ (DS-B75, DS-B76).

<!-- CLAIMS: C-006 -->
On the unbounded $N=32$ grid with 48 radial panels per side, 12 polarization angles and 6 transfer panels, the control response at $q=0.8$ and $m=0$ has $D_T=2.756558985131$ and $v_T=0.983731595242$. There the static pair-source test gives $\partial_h K_T\simeq3.4803$, $\partial_h D_T\simeq-25.5921$ and $\partial_h v_T\simeq-2.3576$. These derivatives obey $\delta D_T=-D_T^2v_T^2\delta K_T$ and $\delta v_T=-f_Tv_T^2\delta K_T$ from the two-field block. At source step $5\times10^{-6}$ the numerical chain residuals are $2.85\times10^{-6}$ and $5.25\times10^{-8}$ or smaller. This is a response of the projected closure. The full irreducible dark gauge vertex, a conserving microscopic closure with its gauge constraints, a proof of convergence of the interacting frequency windows, and real-frequency pole extraction are **NOT COMPUTED** (DS-B76).
