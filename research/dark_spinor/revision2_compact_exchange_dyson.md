# Coupled compact exchange, screening, and induced vertex on a periodic lattice

<!-- CLAIMS: C-001 -->
Use a balanced opposite-charge Nambu block $(c_+,c_-^\dagger)$, so its residual charge vertex is $I_2$. Keep temporal density exchange and place the problem on a periodic $4^3$ cubic momentum lattice and a circular fermionic Matsubara grid at $T=0.045$ in band half-width units. This is a microscopic-interaction truncation with a lattice regulator. Use $\xi(\mathbf k)=-\sum_{j=1}^3\cos k_j/3-0.12$, fermionic $\omega_n=(2n+1)\pi T$, and bare inverse $G_{0,p}^{-1}=i\omega_n I_2-\xi(\mathbf p)\tau_3$. Write $\widehat{\mathbf q}^{\,2}=4\sum_j\sin^2(q_j/2)$. The massive exchange is $V_M=4.2/(1+\widehat{\mathbf q}^{\,2})$ and the reference Abelian interaction is $D_0=0.15/(\widehat{\mathbf q}^{\,2}+0.25)$. Their coefficients are specified effective inputs for the temporal channels. This calculation uses no auxiliary self-energy pole.

<!-- CLAIMS: C-002 -->
For momenta that include the Matsubara indices, write $w=T/4^3$. The exchange and ring equations solved together are
$$
G_p=(G_{0,p}^{-1}-\Sigma_p)^{-1},\qquad
\Sigma_p=-w\sum_q[V_M(q)+D(q)]G_{p-q},
$$
$$
\Pi(q)=-w\sum_p{\rm tr}[G_{p+q}G_p]+\Pi_{\rm tail}(q),
\qquad D(q)=[D_0(q)^{-1}+\Pi(q)]^{-1}.
$$
Cyclic momentum and frequency shifts are used. The neutral fixed reference $\Pi_{\rm tail}$ adds the complete free lattice Lindhard bubble and subtracts the free bubble evaluated on the same finite grid. It compensates the free frequency truncation while keeping the interacting difference on the mesh. For twelve Matsubara modes the off-diagonal self-energy at the lowest sampled frequency and nearest band energy is $0.14271677$ in half-width units. The maximum Dyson residual is below $3.0\times10^{-11}$. At zero spatial momentum the internal ring bubble gives $\Pi(0)=0.1197214$ and $\Pi(i2\pi T)=0.0124343$. The latter is an internal bubble diagnostic. The conserved external response is obtained by differentiating the entire system (DS-B58, DS-B59).

<!-- CLAIMS: C-003 -->
For a probe with external four-transfer $Q$ and bare inverse variation $J_p$, set $X_p=\delta G_{p+Q,p}$ and $\Gamma_p=J_p-\delta\Sigma_p$. Then $X_p=-G_{p+Q}\Gamma_pG_p$. In this linearized system,
$$
\begin{aligned}
\delta\Pi_q &=-w\sum_p \operatorname{tr}
 [X_{p+q}G_p+G_{p+q+Q}X_p],\\
\delta D_q &=-D(q+Q)\delta\Pi_q D(q),\\
\delta\Sigma_p &=-w\sum_q[(V_M(q)+D(q))X_{p-q}+\delta D_q G_{p-q}].
\end{aligned}
$$
The fixed reference has zero variation. At a one-step frequency shift and spatial transfer $(\pi/2,0,0)$, the temporal source is the circular-mesh difference $i(\omega_{n\oplus1}-\omega_n)I_2$, including wraparound. The independently solved temporal and spatial vertex components add to $G^{-1}_{p+Q}-G^{-1}_p$ with a maximum matrix-entry discrepancy of $9.58\times10^{-12}$. Their sum gives zero variation of the internal ring polarization in the pure-gauge direction to $8.82\times10^{-16}$. A pair-amplitude probe with $J_p=\tau_1$ instead changes the screening. Updating $D$ changes the solved amplitude vertex by $4.70\times10^{-4}$ in the maximum matrix-entry norm compared with freezing $D$ in the variation (DS-B59, DS-B60).

<!-- CLAIMS: C-004 -->
The lattice frequency-cutoff scan gives low-frequency anomalous self-energies $0.155553$, $0.163460$, $0.168821$, and $0.175619$ at 16, 20, 24, and 32 Matsubara modes, respectively. In a separate neutral periodic calculation with the spatially uniform Abelian mode projected out and massless bare exchange for every nonzero spatial mode, the twelve-frequency anomalous self-energy is $0.1418019$ and the external Ward discrepancy is $7.55\times10^{-12}$. The finite spatial lattice, temporal exchange truncation, Matsubara cutoff drift, and distinction between the internal ring bubble and external conserving response delimit the result. A continuum calculation with the full compact gauge propagators and a vertex-dressed internal polarization remains NOT COMPUTED (DS-B58, DS-B59, DS-B61, DS-B62).
