# Continuum contact gap, density screening and pairing vertex

<!-- CLAIMS: C-001 -->
Assume an isotropic, balanced, three-dimensional two-species gas at zero temperature with a real uniform pairing gap $\Delta$. Let $\hbar=1$, choose fermion mass $m_f=1$ and chemical potential $\mu=1/2$ in the chosen units, and keep the inverse $s$-wave scattering length $a_s^{-1}=0$. The pairing saddle uses the attractive contact operator of bare magnitude $g_\Lambda>0$ at relative momentum cutoff $\Lambda$. At the response stage an instantaneous Coulomb field of charge squared $e_d^2=0.15$ couples to number density. A uniform neutralizing background removes the zero spatial mode of this field. Coulomb exchange is omitted from the saddle by assumption. This is the contact BCS saddle with Gaussian pair and Coulomb response.

<!-- CLAIMS: C-002 -->
Write $\varepsilon_k=k^2/(2m_f)$, $\xi_k=\varepsilon_k-\mu$, and $E_k=(\xi_k^2+\Delta^2)^{1/2}$. The vacuum matching is
$$
g_\Lambda^{-1}=\int_{|k|<\Lambda}\!\frac{d^3k}{(2\pi)^3}\frac{1}{2\varepsilon_k}
                 -\frac{m_f}{4\pi a_s}.
$$
The uniform zero-temperature saddle uses $g_\Lambda^{-1}=\int_{|k|<\Lambda}d^3k/[(2\pi)^3 2E_k]$. Equating them leaves the integrable difference $1/(2E_k)-1/(2\varepsilon_k)$ and the finite datum $-m_f/(4\pi a_s)$. Its radial integrand decays as $k^{-2}$ before the change to an infinite-domain quadrature. These are the subtraction and integral tested in DS-B65. [Engelbrecht, Randeria and Sá de Melo, Phys. Rev. B 55, p. 15154, Eq. (3)](https://doi.org/10.1103/PhysRevB.55.15153).

<!-- CLAIMS: C-003 -->
For fixed spatial transfer $q$ and imaginary-frequency magnitude $\Omega$, put $k_\pm=k\pm q/2$, $L=E_{k_+}+E_{k_-}$ and $P_s(k)=(I+s(\Delta\tau_1+\xi_k\tau_3)/E_k)/2$. Here $I$ is the two-dimensional identity, $s=\pm1$, and $\tau_1,\tau_2,\tau_3$ are Pauli matrices in the amplitude, phase and number vertices, respectively. Define the spectral kernel $c_{ij}$ and its integral $C_{ij}$ by
$$
\begin{aligned}
c_{ij}&=\operatorname{Re}\left[
\frac{\operatorname{tr}(\tau_i P_+(k_+)\tau_j P_-(k_-))}{L-i\Omega}
+\frac{\operatorname{tr}(\tau_i P_-(k_+)\tau_j P_+(k_-))}{L+i\Omega}\right],\\
C_{ij}&=\int \frac{d^3k}{(2\pi)^3}\,c_{ij}.
\end{aligned}
$$
At a self-consistent gap the pair block is evaluated as the convergent integral $A_{ij}=\int d^3k/(2\pi)^3[\delta_{ij}/E_k-c_{ij}]$ for $i,j=1,2$, where $\delta_{ij}$ is the Kronecker delta. This combines the term $2/g_\Lambda$ and the loop before removing $\Lambda$. Mixed entries and the density loop converge without this subtraction. Both the gap and the spectral kernels integrate frequency analytically and map momentum magnitude $k=x/(1-x)$ with $0<x<1$. Increasing the number of quadrature points refines the integral over the full domain (DS-B65, DS-B66).

<!-- CLAIMS: C-004 -->
For a total scalar field $\phi$, define the induced amplitude and phase components $u=(\delta\Delta_1,\delta\Delta_2)^t/\phi$; then the simultaneous response equations and the screened field are
$$
A u=C_{a3},\qquad \Pi_{\rm ext}=C_{33}+C_{3a}u,
\qquad D(q,i\Omega)=\big[q^2/(4\pi e_d^2)+\Pi_{\rm ext}\big]^{-1}\quad(q\ne0),
$$
where $a$ indexes the two pair components. Thus the scalar vertex per total field is $\tau_3+u_1\tau_1+u_2\tau_2$, and $D$ is the ratio of the total field to an external charge source in these conventions. At $q=0$, $\Omega\ne0$, the exact solution has $u_1=0$ and $u_2=2\Delta/\Omega$. Its density polarization cancels because $C_{a3}=2\Delta A_{a2}/\Omega$ and $C_{33}=-2\Delta C_{32}/\Omega$. This is the uniform dynamical number Ward check (DS-B66).

<!-- CLAIMS: C-005 -->
The unbounded gap is $\Delta=0.581100280895$. The 1024-panel Rust sequence at $\Lambda=8,32,128$ is $0.50840394$, $0.56204277$, $0.57627659$. At $|q|=0.8$ and $\Omega=0.6$ the independent continuum integral gives $u=(-0.385192,1.190387)$, bare density ring $C_{33}=0.0782340$, conserving polarization $\Pi_{\rm ext}=0.0763766$ and $D=2.404383$. At $q=0$, $\Omega=0.6$, the bare loop is $0.08106762$, while the completed density response obeys the exact cancellation. The two finest Rust grids shift $D$ at $|q|=0.8$, $\Omega=0.6$ by about $1.1\times10^{-5}$, and the highest grid agrees with independent Wolfram integration to $3.8\times10^{-6}$ (DS-B65, DS-B66).

<!-- CLAIMS: C-006 -->
A frequency-dependent microscopic anomalous self-energy in the spatial continuum, Coulomb feedback into that saddle, and matching to the dark microscopic two-body amplitude are **NOT COMPUTED** here.
