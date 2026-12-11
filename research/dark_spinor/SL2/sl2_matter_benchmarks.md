# SL2 flat matter gaps and vacuum cutoff

## Mixed-species spin singlet

<!-- CLAIMS: C-001 -->
In SL2.2 take two positive-energy species in a flat coframe with opposite intrinsic parities, equal mass $m_f$, matching chemical potential $\mu>0$, and a fixed attractive singlet contact interaction defined by scattering length $a_s$. The balanced continuum mean-field model omits the compact gauge and spin-gravity exchange in this benchmark. Angles and internal indices are projected to a spatial $s$ wave and a compact singlet. Use $\hbar=1$. The zero-temperature excitation at momentum $k$ has $E_k=\sqrt{\xi_k^2+\Delta^2}$ with $\xi_k=k^2/(2m_f)-\mu$ and nonnegative gap $\Delta$. The zero-temperature limit of the instantaneous Matsubara sum is the frequency integral of $(\omega^2+E_k^2)^{-1}$ with measure $d\omega/(2\pi)$ and equals $1/(2E_k)$ (DS-B78).

<!-- CLAIMS: C-002 -->
Write $\varepsilon_k=k^2/(2m_f)$. Fix the bare coupling as a function of the momentum cutoff by matching the vacuum two-body scattering length. Eliminating that coupling gives
$$
\frac{m_f}{4\pi a_s}=\int_0^\infty
 \frac{k^2dk}{2\pi^2}\left(\frac{1}{2\varepsilon_k}-\frac{1}{2E_k}\right).
$$
Let $k_\mu=\sqrt{2m_f\mu}$, $x=k/k_\mu$ and $d=\Delta/\mu$. The dimensionless integral is
$$
\frac{\pi}{2k_\mu a_s}=
\int_0^\infty dx\left[1-\frac{x^2}{\sqrt{(x^2-1)^2+d^2}}\right].
$$
The integrand is regular at $x=0$ and its subtraction is $O(x^{-2})$ at infinity. Rationalizing the integrand produces numerator $1+d^2-2x^2$ over the product of the square root and that square root plus $x^2$. The integration variable $x=1+t/(1-t)$ on the upper interval covers all $x\ge1$ with $0\le t<1$. The right-hand side increases with $d>0$. Rust and Wolfram give $d\simeq0.507256168$ at $1/(k_\mu a_s)=-0.5$ and $d\simeq1.162200562$ at unitarity, $1/(k_\mu a_s)=0$. These values describe the positive-gap branch at fixed chemical potential. Gauge feedback and matter formation do not enter this contact calculation (DS-B78).

## Neutral pseudoscalar vacuum

<!-- CLAIMS: C-003 -->
In SL2.3 take one Dirac adjoint species of mass $m$ with color degeneracy $D=3$ and vanishing number chemical potential. Assume a parity-even local attractive pseudoscalar channel with a real Hubbard–Stratonovich field $P$ and coupling $G>0$. The mean-field Dirac squared mass is $M^2=m^2+P^2$. The filled negative-energy bands with spin degeneracy two and a spatial momentum cutoff $\Lambda$ give the relative effective potential at zero temperature
$$
V_\Lambda(P)-V_\Lambda(0)=\frac{P^2}{2G}
 -2D\int_0^\Lambda\frac{p^2dp}{2\pi^2}
 [\sqrt{p^2+M^2}-\sqrt{p^2+m^2}].
$$
The subtraction sets the symmetric value to zero for this comparison. The model imposes an attractive four-fermion interaction in this channel (DS-B79).

<!-- CLAIMS: C-004 -->
Define $I_\Lambda(M)=\int_0^\Lambda p^2dp/(2\pi^2\sqrt{p^2+M^2})$. The gap equation is $P[1/G-2DI_\Lambda(M)]=0$, and $G_c=[2DI_\Lambda(m)]^{-1}$. Since $I_\Lambda(M)$ strictly decreases with $M>0$, for $G>G_c$ there is one positive minimum and its parity-reflected partner. In units with $m=1$, choose $\Lambda=4$ and $G=1.2G_c$. Both numerical implementations give $G_c\simeq0.456998807$, $|P|\simeq1.792963768$ and relative potential $\Delta V\simeq-0.257243428$ at the minimum. The free quasiparticle pair threshold at zero spatial momentum in that background is $2M\simeq4.105956197$. A collective pole needs a two-particle response calculation (DS-B79).

<!-- CLAIMS: C-005 -->
Now vary $\Lambda$ and fix the gap at this minimum $P=P_\star$ by tuning only $G$ through $1/G(\Lambda)=2D I_\Lambda(\sqrt{m^2+P_\star^2})$. Expand the subtracted square roots at large $p$. The quadratic subtraction at the moving saddle cancels the leading power of $\Lambda$ but leaves
$$
\Delta V_\Lambda(P_\star)
=-\frac{D P_\star^4}{8\pi^2}\log(\Lambda/m)+O(1).
$$
For successive cutoffs $64$ and $128$, the slope with respect to $\log\Lambda$ is about $-0.392416$ and the analytic coefficient is about $-0.392661$. A finite vacuum energy difference at fixed gap would require additional renormalization conditions or a finite physical cutoff. An additive vacuum term shifts the gravitational source, so the imposed symmetric reference alone supplies no absolute cosmological density (DS-B79).
