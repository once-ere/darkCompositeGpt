# Zeugon and dark-radiation populations with kinetic decoupling

<!-- CLAIMS: C-001 -->
Assume a charge-symmetric gas of zeugons of mass $M$ and a separate thermal bath of massless $A^3$ quanta. Keep the tree channel $\mathcal Z^+\mathcal Z^-\leftrightarrow A^3 A^3$ and its leading Coulomb enhancement. The coupling is $\alpha_d=0.1$. Let $T_d$ be the dark radiation temperature, $T_\gamma$ the visible bath temperature, and $T_Z$ the kinetic temperature of an assumed Maxwellian zeugon distribution. The two sectors conserve their bath entropies separately after the imposed initial high-temperature ratio $\xi_0=T_d/T_\gamma=0.5$. Treat the radiation and background expansion as prescribed and neglect heating of the bath by the dilute zeugon population in the integration interval. The kinetic equation also omits the energy moment of annihilation and inverse production.

<!-- CLAIMS: C-002 -->
Let $x=M/T_d$, $w=\log(T_Z/T_d)$ and $u=1/(\lambda Y)$, where $Y=(n_++n_-)/s_{\rm vis}$ is the total yield per visible entropy density and $\lambda=\sqrt{\pi/45}\sqrt{106.75}\,M_{\rm Pl}(19\pi\alpha_d^2/9)/(\xi_0 M)$. Here $M_{\rm Pl}=G_N^{-1/2}$ is the Planck mass. For $n_+=n_-=n/2$, the rate entering the total yield is one half of the opposite-charge pair rate, giving the coefficient $19\pi\alpha_d^2/(9M^2)$ in $\lambda$. The low-energy transport cross section on a charge-one vector is the Thomson value $\sigma_T=8\pi\alpha_d^2/(3M^2)$. The drag coefficient for radiation density $\rho_{A^3}=\pi^2 T_d^4/15$ is $\gamma=4\rho_{A^3}\sigma_T/(3M)$. With $H$ the expansion rate, $d\log x/dt=H$ because the dark radiation temperature redshifts inversely with the scale factor. The two equations in $\log x$ are
$$
\begin{aligned}
\frac{d w}{d\log x}&=-1+2(\gamma/H)(e^{-w}-1),\\
\frac{d u}{d\log x}&=\frac{\mathcal F}{x}
  \left[S(xe^{-w})-S(x)(\lambda Y_{\rm eq}u)^2\right].
\end{aligned}
$$
Here $S$ is the thermal average of the attractive Coulomb enhancement and $Y_{\rm eq}$ is the six-spin-state Maxwell–Boltzmann equilibrium yield at $T_d$. The inverse term uses the bath temperature. The expansion coefficient is $\mathcal F=(g_s/106.75)(\xi_0/\xi)\sqrt{106.75/g_{\rm tot}}$, with $\xi=T_d/T_\gamma=\xi_0(g_s/106.75)^{1/3}$, visible entropy count $g_s$, and $g_{\rm tot}$ the full background energy density in units of $\pi^2 T_\gamma^4/30$ (DS-G32, DS-G38, DS-G50, DS-G78). [Spin-independent low-energy Compton limit](https://arxiv.org/pdf/1410.4148#page=2).

<!-- CLAIMS: C-003 -->
The visible entropy and energy counts interpolate smoothly from $106.75$ to $3.91$ and $3.36$, respectively. Matter is normalized to equality at photon temperature $0.8$ eV, and a prescribed constant background contribution uses today's ratio $\rho_\Lambda/\rho_m=0.685/0.315$. The integration starts at $x=14$ in chemical equilibrium and ends at $T_\gamma=2.348\times10^{-4}$ eV. In tight coupling it sets $w=0$ until $\gamma/H=500$, then integrates the kinetic equation with the leading tight-coupling offset. A check starts at $x=12$ and switches at $\gamma/H=250$. The numerical approximation drops inverse production for $x\ge100$ (DS-G78).

<!-- CLAIMS: C-004 -->
Fitting the total zeugon abundance to $\Omega_Z h^2=0.120$ gives $M\simeq17.20469\,{\rm TeV}$ and a dark temperature of approximately $23.55$ MeV at $\gamma/H=1$. The total present yield is $2.542\times10^{-14}$, divided equally between positive and negative zeugons. At the same mass, forcing kinetic equilibrium to persist instead gives $\Omega_Zh^2\simeq0.12293$. The residual photons have $T_d/T_\gamma=0.16605$, number ratio $n_{A^3}/n_\gamma=0.00457845$, and contribution $\Delta N_{\rm eff}=0.00334755$. These are predictions of the specified background, initialization, and reaction set. Radiative bound-state capture, the abundance of other dark species, and the perturbation history remain NOT COMPUTED (DS-G78, DS-G79).
