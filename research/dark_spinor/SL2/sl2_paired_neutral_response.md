# Density and transverse response of a neutral paired block in SL2.2

## Quadratic matter model and Ward identity

<!-- CLAIMS: C-001 -->
Consider one mixed-species paired block at zero temperature, on fixed flat geometry. The two constituent fermions have residual Abelian charges $+g_d$ and $-g_d$, with $g_d$ the gauge coupling. The gap $\Delta>0$ is real, constant and prescribed. It is gauge neutral because the pair charges sum to zero. In the two-component Nambu basis consisting of a particle of charge $+g_d$ and a hole of charge $+g_d$, the charge matrix divided by $g_d$ is the identity $I_2$. With $\tau_1,\tau_3$ the first and third Pauli matrices in that basis, the inverse Euclidean propagator is $G^{-1}(i\omega,\xi)=i\omega I_2-\xi\tau_3-\Delta\tau_1$. Here $\xi$ is the energy from the Fermi surface and $\omega$ is Euclidean frequency. The linearized dispersion has Fermi velocity magnitude $v_F$ and constant radial density of states $D$ for one normal component (DS-B91).

<!-- CLAIMS: C-002 -->
Use a spatial probe of magnitude $q$ and Euclidean frequency $\nu$. Let $x$ be the cosine between the probe and the Fermi momentum direction $\hat{\boldsymbol p}$. The incoming and outgoing energies are $\xi_\pm=\xi\pm\delta$ with $\delta=v_F q x/2$. Divide both probe vertices by $g_d$. The temporal vertex is $I_2$ and the spatial vertex from the kinetic term is $v_F\hat{\boldsymbol p}\tau_3$. The contraction $i\nu I_2-v_Fqx\tau_3$ is precisely $G^{-1}(i(\omega+\nu),\xi_+)-G^{-1}(i\omega,\xi_-)$. The fixed gap cancels out of this Ward identity because the residual charge matrix commutes with it (DS-B91).

## Density screening in the paired block

<!-- CLAIMS: C-003 -->
Let $E_\pm=\sqrt{\xi_\pm^2+\Delta^2}$ and $\boldsymbol n_\pm=(\Delta,0,\xi_\pm)/E_\pm$. At zero temperature the negative-energy band is occupied. The two interband projector overlaps of the density vertex have the same weight $(1-\boldsymbol n_+\cdot\boldsymbol n_-)/2$. Summing the two transitions gives the charge polarization
$$
\chi_\rho(q,\nu)=g_d^2 D\int_{\mathbb R}d\xi\int_{-1}^1\frac{dx}{2}
 \frac{(1-\boldsymbol n_+\cdot\boldsymbol n_-)(E_++E_-)}
      {\nu^2+(E_++E_-)^2} .
$$
This spectral formula has no loop-frequency cutoff. At fixed $q$ its large-$|\xi|$ density integrand decays as $|\xi|^{-5}$, because the coherence numerator is proportional to $\Delta^2\delta^2$ divided by four powers of $|\xi|$. At $q=0$ the interband density spectral weight and resulting polarization vanish for every $\nu$ (DS-B91).

<!-- CLAIMS: C-004 -->
Normalize by $\chi_N=2g_d^2 D$, the static long-wavelength response scale of the corresponding unpaired block. Set $w=v_Fq/(2\Delta)$ and $\alpha=\nu/(2\Delta)$. In the limit $w\to0$ at fixed $\alpha$,
$$
\lim_{w\to0}\frac{\chi_\rho(q,\nu)}{\chi_N w^2}=S_\rho(\alpha),
\qquad S_\rho(\alpha)=\frac16\int_{-1}^1
 \frac{1-h^2}{1+\alpha^2(1-h^2)}\,dh .
$$
The angular mean of $x^2$ is $1/3$. The coherence numerator expands as $2\Delta^2\delta^2/(\xi^2+\Delta^2)^2$, and the substitution $h=\xi/\sqrt{\xi^2+\Delta^2}$ gives the radial integral above. The large-$|\xi|$ bound on the coherence numerator divided by $\delta^2$ justifies bringing the expansion into the integral. At $\alpha=0$, $S_\rho=2/9$. Thus the paired density response starts at order $q^2$ in this static limit. In the Coulomb-gauge density propagator $D_{00}=(q^2+\chi_\rho)^{-1}$ it changes the coefficient of the forward pole. This block has no constant static screening mass (DS-B91).

## Uniform transverse current

<!-- CLAIMS: C-005 -->
At zero spatial momentum, one transverse component has squared angular weight $v_F^2/3$. Its Nambu insertion $\tau_3$ gives the interband overlap $\Delta^2/(\xi^2+\Delta^2)$ for one transition. Match the diamagnetic coefficient to the parabolic normal band, $K_{\rm dia}=2g_d^2 D v_F^2/3$. For this relation, $D=m_fk_F/(2\pi^2)$ and $v_F=k_F/m_f$ per normal component, with fermion mass $m_f$ and Fermi momentum $k_F$. The transverse coefficient after subtracting the paramagnetic loop is
$$
\frac{K_T(0,\nu)}{K_{\rm dia}}=1-\frac12\int_{-1}^1
 \frac{dh}{1+\alpha^2(1-h^2)}.
$$
The same compact integrals give $K_T(0,\nu)/K_{\rm dia}=3\alpha^2 S_\rho(\alpha)$. It vanishes at $\nu=0$. The uniform response at $\nu=2\Delta$ is about $0.376775K_{\rm dia}$, while the density coefficient $S_\rho(1)$ is about $0.125592$. The figure shows the two normalized responses. This is the quadratic neutral paired response with an imposed gap and the specified current vertices. A nonlinear gap equation, nonuniform transverse screening, and a dynamically dressed vertex are NOT COMPUTED here (DS-B91).
