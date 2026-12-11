# Revision 3 spatial response and small-momentum pole

## Momentum prescription and spin trace

<!-- CLAIMS: C-001 -->
Use the neutral pseudoscalar Hartree contact saddle at zero density, with three dark adjoint components and a sharp spatial cutoff $\Lambda$. Express the bare mass $m$, auxiliary saddle value $s$, loop three-momentum $\mathbf r$, external three-momentum $\mathbf q$, and real frequency $w$ in units of $\Lambda$. Keep the integration region $|\mathbf r|\le 1$ fixed at nonzero $\mathbf q$ and use $\mathbf r_\pm=\mathbf r\pm\mathbf q/2$ on the two legs. The coupling $g=G_P\Lambda^2$ is dimensionless. The results below concern this particular cutoff prescription.

<!-- CLAIMS: C-002 -->
The Dirac Hamiltonians have the form $H_\pm=\boldsymbol{\alpha}\cdot\mathbf r_\pm+\beta m+sB$. Here $\alpha_i,\beta$ are the Dirac Hamiltonian matrices, and the Hermitian pseudoscalar vertex $B=-i\gamma^0\gamma^5$ squares to the identity and anticommutes with them. The positive energies are $E_\pm=\sqrt{|\mathbf r_\pm|^2+m^2+s^2}$. Multiplying the energy projectors with two insertions of $B$ gives the spin trace $T=1+(r^2-q^2/4+m^2-s^2)/(E_+E_-)$. A particle–antiparticle transition uses the energy sum $S=E_++E_-$. Thus the dimensionless inverse retarded kernel near and below the continuum is
$$
K_R(t,q)=g^{-1}-\frac{3}{\pi^2}\int_0^1 dr\,r^2
      \left\langle\frac{T S}{S^2-t}\right\rangle_y,\qquad t=(w+i0)^2.
$$
Here $\langle\cdot\rangle_y$ averages the angle cosine between $\mathbf r$ and $\mathbf q$. The factor three is the internal multiplicity after taking the spin trace. Setting $q=0$ gives $T=2(1-s^2/E^2)$ and $S=2E$ with $E=\sqrt{r^2+m^2+s^2}$ (DS-G58, DS-G64, DS-G65).

## Static and on-shell derivatives

<!-- CLAIMS: C-003 -->
The angle-averaged coefficients of $q^2$ in $S$ and $T$ are $S_2=(1-r^2/(3E^2))/(4E)$ and $T_2=-1/(4E^2)-(E^2-2s^2)(1/4-r^2/(6E^2))/E^4$. Write $S_0=2E$ and $T_0=2(1-s^2/E^2)$. Differentiation of the kernel gives
$$
Z_s(t)=\left.\partial_{q^2}K_R\right|_{q=0}
=-\frac{3}{\pi^2}\int_0^1 dr\,r^2\left[
\frac{T_2S_0}{S_0^2-t}
-\frac{T_0(S_0^2+t)S_2}{(S_0^2-t)^2}
\right].
$$
At the benchmark $m=0.1$ and $g=1.25g_c$, with $g_c$ the homogeneous critical coupling, the static spatial coefficient is $Z_s(0)=0.036343111038$ and the derivative at the zero-momentum pole is $Z_s(t_*)=0.102533575446$ (DS-G56, DS-G64, DS-G65).

<!-- CLAIMS: C-004 -->
The zero-momentum pole has $t_*=4s^2$. In the convention where the propagator pole is $Z_{\rm pole}/(t_*-t)$, the inverse kernel slope is $\partial_t K_R(t_*,0)=-1/Z_{\rm pole}$. Implicit differentiation therefore gives $t_*(q)=t_*(0)+Z_{\rm pole}Z_s(t_*)q^2+O(q^4)$, with coefficient $1.102224313451$. The plotted lines display only these two derivatives. The cutoff breaks boost invariance, so this expansion supplies neither a front velocity nor a regulator-independent dispersion law (DS-G59, DS-G64, DS-G65).
