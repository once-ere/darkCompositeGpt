# Revision 2 balanced off-shell gap with static screening feedback

<!-- CLAIMS: C-001 -->
Use two degenerate opposite-parity Dirac adjoints at zero temperature and a real spin-singlet gap profile $\Delta(p)$ in a fixed compact singlet. Let $k_F$ be the Fermi momentum, $v_F=k_F/m_d$ the velocity for dark fermion mass $m_d$, and $N_0=m_d k_F/(2\pi^2)$ the density of states of one branch. Restrict the central energy $\xi=v_F(k-k_F)$ to $|\xi|<\omega_c$. The static Born approximation retains the massive mediator of mass $m_Z$ and a residual Abelian propagator. The residual polarization below is an explicitly chosen closure. It uses the Fermi-surface gap $\Delta_F=\Delta(k_F)$ in a wide-shell, balanced bubble and holds that bubble shape fixed within each gap iteration.

<!-- CLAIMS: C-002 -->
Write $\alpha_d=g_d^2/(4\pi)$, $q$ for the transfer magnitude, and $m_D^2=8g_d^2N_0$ for the normal Debye scale of the charged branches. The static paired-screening closure uses
$$
\begin{aligned}
I_{\rm s}(p,k)&=\frac{1}{2pk}\int_{|p-k|}^{p+k}
   \frac{q\,dq}{q^2+m_D^2 L(q/(2k_F))F(v_F q/\Delta_F)},\\
L(t)&=\frac12+\frac{1-t^2}{4t}\log\left|\frac{1+t}{1-t}\right|,\\
F(x)&=1-\int_0^1 dy\,
  \frac{\operatorname{asinh}(xy/2)}{(xy/2)\sqrt{1+(xy/2)^2}} .
\end{aligned}
$$
Use the continuous limits in $L$ and in the integrand defining $F$. The massive average is $I_Z(p,k)=\log[(m_Z^2+(p+k)^2)/(m_Z^2+(p-k)^2)]/(4pk)$. The compact singlet kernel is $G=g_d^2[(4/3)I_Z+(2/3)I_{\rm s}]$. For the normal-screened comparison replace $F$ by one. The massive-only comparison omits the residual term (DS-G12, DS-B04, DS-B15, DS-B40, DS-B41, DS-B44).

<!-- CLAIMS: C-003 -->
Solve the static fixed-point equation
$$
\Delta(p)=\frac{N_0}{2}\int_{-\omega_c}^{\omega_c}
 G(p,k;\Delta_F)\frac{\Delta(k)\,d\xi}{E_k},\qquad
 E_k=\sqrt{\xi^2+\Delta(k)^2}.
$$
The radial integral retains the forward logarithm. The discretization averages the on-diagonal kernel over the corresponding internal radial cell. At $\alpha_d=0.1$, $k_F=m_Z$, $m_d=5m_Z$ and $\omega_c=0.02m_Z$, the values of $\Delta_F/m_Z$ are $0.000114439489$, $0.000477851188$ and $0.000482919965$ for massive-only, normal-screened and paired-screened feedback, respectively. A second seed and comparison of 48- and 96-point radial grids recover the same paired branch to the tested precision. The figure compares the full radial profiles (DS-B42, DS-B43, DS-B44, DS-B45).

<!-- CLAIMS: C-004 -->
At the converged feedback profile, a uniform rescaling of the input gap gives $\max_i(D{\cal M}[\Delta])_i/\Delta_i\simeq0.7761$, where $D{\cal M}[\Delta]$ is the directional derivative of the gap update along the input profile $\Delta$. With the screening kernel frozen at its converged value, the stationary grand-potential density relative to the normal state is $-N_0\int d\xi\, [E_k-|\xi|]^2/(2E_k)$. Its value is approximately $-2.95\times10^{-8}m_Z^4$ for the paired-screened profile. The directional response is a diagnostic of the numerical gap map. A conserving dynamical vertex and gravitational variation of a functional that includes the screening update remain NOT COMPUTED (DS-B45).
