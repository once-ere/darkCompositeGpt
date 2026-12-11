# Revision 2 forward exchange in a fully gapped pair block

<!-- CLAIMS: C-001 -->
Assume the balanced opposite-charge pair block at zero temperature, with gap $\Delta$, branch density of states $N_0$, Fermi speed $v_F$, and the fixed central shell half-width $\omega_c$. Write $s=\omega_c/\sqrt{\omega_c^2+\Delta^2}$ and $C=(s-s^3/3)/12$. Its normalized static susceptibility is $\chi(q)/(2N_0)=C(v_Fq/\Delta)^2+O(q^4)$ for transfer magnitude $q$. In the static bubble approximation its small-transfer propagator is $1/(\epsilon_{\rm stat}q^2)$, where $\epsilon_{\rm stat}=1+2g_d^2N_0 C(v_F/\Delta)^2$ and $g_d$ is the residual Abelian coupling. Work only in the forward window $q\leq q_*=0.1\Delta/v_F$ and add an auxiliary infrared mass $\eta$ through $1/[\epsilon_{\rm stat}(q^2+\eta^2)]$ (DS-B40, DS-B42).

<!-- CLAIMS: C-002 -->
The angle average of that forward propagator at equal Fermi momenta $k_F$ and with $q_*<2k_F$ is
$$
\frac{1}{4k_F^2\epsilon_{\rm stat}}\log\frac{q_*^2+\eta^2}{\eta^2}.
$$
The factor follows from $q^2=2k_F^2(1-y)$ and the measure $dy/2$ for angle cosine $y$. Reducing $\eta$ by a factor of ten increases the unscaled logarithm by about $4.605170$ as $\eta/q_*$ tends to zero. At $k_F=m_Z$, $v_F=0.2$, $\alpha_d=g_d^2/(4\pi)=0.1$, $N_0=5m_Z^2/(2\pi^2)$ and $\Delta=\omega_c/\sinh(3\pi/\log5)$ with $\omega_c=0.02m_Z$, one obtains $\epsilon_{\rm stat}\simeq107883$ and $q_*/m_Z\simeq5.72571\times10^{-5}$. A finite constant on-shell interaction cannot be obtained by inserting this bubble and removing $\eta$ (DS-B42).

<!-- CLAIMS: C-003 -->
For the external leg at $k_F$ and an internal radial energy $\xi$, retain $|\xi|/v_F$ as the lower transfer and approximate the angular prefactor with $k_F^2$. The forward window exists for $|\xi|\leq v_F q_*$. Multiplying by the gap weight $(\xi^2+\Delta^2)^{-1/2}$ and integrating over this radial interval gives
$$
J(\eta)=\frac{a}{2k_F^2\epsilon_{\rm stat}}
\int_0^1 \frac{\log[(1+\beta^2)/(z^2+\beta^2)]}{\sqrt{1+a^2z^2}}\,dz,\qquad
a=\frac{v_Fq_*}{\Delta},\quad \beta=\frac{\eta}{q_*}.
$$
At $\eta=0$ the dimensionless integral is approximately $1.99889188$. It remains finite because the endpoint logarithm is integrable. In the stated benchmark $m_Z^2J(0)\simeq9.26417\times10^{-7}$. This tests the forward contribution with a fixed gap. The full momentum dependence, gap iteration, and vertex corrections remain NOT COMPUTED (DS-B43).
