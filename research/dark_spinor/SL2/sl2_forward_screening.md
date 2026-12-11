# The forward logarithm in frequency-dependent SL2.2 screening

## Normal-state response

<!-- CLAIMS: C-001 -->
Use the balanced, zero-temperature nonrelativistic normal gas of SL2.2 on a fixed flat coframe, the coordinate basis expressed in a flat Lorentz frame. Let $m_f>0$ be the fermion mass, $k_F>0$ the common Fermi momentum, and $g_d\ne0$ the gauge coupling. There are $N_{\rm ch}>0$ charged species components of spin degeneracy two. They contribute the number density $n=N_{\rm ch}k_F^3/(3\pi^2)$. Let $q>0$ denote the magnitude of the spatial transfer, $\nu\geq0$ the magnitude of the Euclidean frequency transfer, and $l$ the internal momentum magnitude. The normal-state density polarization $\chi(q,\nu)$ is the linear density response including both powers of the gauge coupling. In Coulomb gauge the screened density propagator at this order is $D_{00}(q,\nu)=1/[q^2+\chi(q,\nu)]$ (DS-B84, DS-B88).

<!-- CLAIMS: C-002 -->
For $\nu>0$, the angular integral of the density loop can be evaluated before integrating the Fermi sphere in $l$. Set $A=q^2/(2m_f)$ and $B=lq/m_f$. With $C=g_d^2N_{\rm ch}/\pi^2$, the result is
$$
\chi(q,\nu)=C\int_0^{k_F}\!l^2
 \frac{1}{2B}\log\frac{\nu^2+(A+B)^2}{\nu^2+(A-B)^2}\,dl .
$$
The integrand at $l=0$ is interpreted by continuity. Expanding the angle integral about $q=0$ at fixed positive $\nu$ gives $q^2/(m_f\nu^2)-l^2q^4/(m_f^3\nu^4)+O(q^6)$. The expansion is uniform for $0\le l\le k_F$ at such fixed $\nu$. With $\omega_p^2=g_d^2n/m_f$ and $M_\nu=C k_F^5/(5m_f^3\nu^4)$, it gives
$$
\chi(q,\nu)=\frac{\omega_p^2}{\nu^2}q^2-M_\nu q^4+O(q^6).
$$
Consequently $\lim_{q\to0^+}q^2D_{00}(q,\nu)=1/(1+\omega_p^2/\nu^2)$ for every $\nu>0$. For fixed $q>0$, the limit $\nu\to0^+$ gives the static loop. In the angular primitive the possible logarithm at $l=q/2$ is integrable in $l$, and for $\nu$ bounded above its absolute value is bounded by a constant plus the absolute value of the logarithm at $\nu=0$. At $\nu=0$, the static response tends to $C m_fk_F$ and $D_{00}(q,0)$ stays finite. Thus the zero-frequency and zero-momentum limits of $\chi$ depend on the order in which they are taken (DS-B84, DS-B88).

## Subtracting the angular singularity

<!-- CLAIMS: C-003 -->
Let $k,p>0$ be the outgoing and incoming radial momenta of the pair. The angle-independent projection of the density exchange uses $s=q^2$ and $s_\pm=(k\pm p)^2$. Define $h_\nu=1+\omega_p^2/\nu^2$ for $\nu>0$ and
$$
R_\nu(s)=\frac{1}{s+\chi(\sqrt{s},\nu)}-\frac{1}{h_\nu s}.
$$
The expansion above gives $R_\nu(0)=M_\nu/h_\nu^2$ by continuity. Thus for $k\ne p$ the angular exchange is exactly
$$
b_\nu(k,p)=\frac{g_d^2}{4kp}\left[
 \frac{1}{h_\nu}\log\frac{s_+}{s_-}
 +\int_{s_-}^{s_+}R_\nu(s)\,ds\right].
$$
The factor $1/(4kp)$ comes from the polar-angle average after changing variables to squared transfer. At fixed $k>0$, the first term grows logarithmically as $p\to k$. Its integral against any locally bounded radial weight near $p=k$ is finite because $\int_0^\delta|\log t|\,dt<\infty$ for finite $\delta>0$. The integral of $R_\nu$ remains continuous at $p=k$, whereas the full angle integral diverges there. Separating these two terms therefore gives an explicit way to evaluate the radial kernel near equal momenta, without keeping a forward momentum cutoff at fixed $\nu>0$ (DS-B88).

## Benchmark and scope

<!-- CLAIMS: C-004 -->
For $m_f=3$, $k_F=2$, $g_d=0.4$, and $N_{\rm ch}=4$, the small-$q$ scaled propagator limits are approximately $0.4096661$ at $\nu=0.2$ and $0.8619854$ at $\nu=0.6$. At $k=p=k_F$ and $\nu=0.2$, the remainder term including its factor $g_d^2/(4kp)$ is approximately $0.0214628$. The figure shows the propagator and the angular subtraction. This logarithm is a local, integrable feature of the radial density kernel at positive transfer frequency in the normal-gas approximation. Summing over all transfer frequencies in a fully dressed ordered-state gap, screening and transverse vertex equation is NOT COMPUTED here (DS-B88).
