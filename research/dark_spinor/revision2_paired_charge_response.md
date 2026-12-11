# Revision 2 static charge response of a gapped pair

<!-- CLAIMS: C-001 -->
Assume one balanced, fully gapped block with two fermion branches of charges $+1$ and $-1$ under the residual Abelian group, at zero temperature. Assume a constant gap $\Delta>0$, a common Fermi speed $v_F$, and constant density of states $N_0$ per branch. The total charge of a pair is zero. Use a fixed central energy shell with half-width $\omega_c$ and a linear dispersion. A normal block with the same branches has long-wavelength susceptibility $2N_0$ (DS-B10, DS-B40).

<!-- CLAIMS: C-002 -->
In the Nambu basis $(c_+,c_-^\dagger)$, where $c_\pm$ annihilate the two branches, charge density couples to the identity matrix after the Nambu constant is subtracted. Let $\xi$ be the central radial energy and $y$ the cosine relative to the external momentum $\mathbf q$. Set $\xi_\pm=\xi\pm v_F|\mathbf q|y/2$ and $E_\pm=\sqrt{\xi_\pm^2+\Delta^2}$. At zero external frequency the interband contributions give the positive static susceptibility
$$
\chi(\mathbf q)=N_0\int_{-\omega_c}^{\omega_c}d\xi\,\frac12\int_{-1}^1dy\,
\frac{1-(\xi_+\xi_-+\Delta^2)/(E_+E_-)}{E_++E_-}.
$$
The numerator is the interband overlap for the density vertex, including the two orders of the positive- and negative-energy projectors. At zero momentum the projectors are orthogonal, giving $\chi(0)=0$ (DS-B40, DS-B41).

<!-- CLAIMS: C-003 -->
With $x=v_F|\mathbf q|/\Delta$ and $s=\omega_c/\sqrt{\omega_c^2+\Delta^2}$, the small-momentum result is
$$
\frac{\chi(\mathbf q)}{2N_0}
=\frac{s-s^3/3}{12}\,x^2+O(x^4).
$$
The coefficient approaches $1/18$ for $\Delta/\omega_c\to0$. At $\omega_c/\Delta\simeq174.6508$ the normalized response is $0.0497604$ at $x=1$, $0.4247403$ at $x=5$, and $0.7931702$ at $x=20$. The dashed line in the figure is the long-wavelength normal reference (DS-B40, DS-B41).

<!-- CLAIMS: C-004 -->
For this block, adding the bubble $g_d^2\chi(\mathbf q)$ to the static inverse propagator $|\mathbf q|^2$ changes its quadratic coefficient, where $g_d$ is the Abelian coupling. The block supplies no momentum-independent Debye term at zero temperature. Contributions of unpaired or gapless charged populations, finite-temperature effects, and a gauge-consistent self-consistent gap remain NOT COMPUTED in this calculation (DS-B40, DS-B41).
