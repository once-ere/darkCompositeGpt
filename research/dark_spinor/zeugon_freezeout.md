# A one-channel zeugon freeze-out benchmark

## Assumptions and number evolution

<!-- CLAIMS: C-001 -->
Take a homogeneous, charge-symmetric thermal gas of the two zeugon charges $Z^\pm$, of mass $M=m_Z$. Let $T'$ and $T$ be dark and visible temperatures. Prescribe a constant $\xi_f=T'/T$ around freeze-out and set $x=M/T'$. Assume visible radiation dominates expansion with constant energy and entropy counts $g_*$ and $g_{*s}$, visible comoving entropy is conserved, and the residual dark vectors remain a thermal bath. Use units $\hbar=c=k_B=1$. Only the nonrelativistic tree channel $Z^+Z^-\to A^3 A^3$ is retained.

<!-- CLAIMS: C-002 -->
Let $n=n_++n_-$ be the total number density and let $n_{\rm eq}$ be its thermal-equilibrium value. Each reaction removes two particles and $n_+=n_-=n/2$. The net collision term is $-2\langle\sigma v\rangle_{+-}(n^2-n_{\rm eq}^2)/4$. The effective rate for the total density is thus $\sigma_{\rm eff}=\langle\sigma v\rangle_{+-}/2=19\pi\alpha_d^2/(9M^2)$, using the threshold result and coupling $\alpha_d$ from DS-G32 (DS-G34).

<!-- CLAIMS: C-003 -->
Define $Y=n/s$, with visible entropy density $s=(2\pi^2/45)g_{*s}T^3$, and $Y_{\rm eq}=n_{\rm eq}/s$. The Hubble rate is $H=(4\pi^3g_*/45)^{1/2}T^2/M_{\rm Pl}$, where $M_{\rm Pl}=G_N^{-1/2}$ is the unreduced Planck mass and $G_N$ is Newton's constant. Under the assumptions, $dx/dt=Hx$ for cosmological time $t$. Consequently $dY/dx=-\lambda(Y^2-Y_{\rm eq}^2)/x^2$ with $\lambda=\sqrt{\pi/45}(g_{*s}/\sqrt{g_*})(M_{\rm Pl}M/\xi_f)\sigma_{\rm eff}$. For prescribed matching point $x_f$ and initial yield $Y_f=Y(x_f)$, dropping inverse production for $x\ge x_f$ gives $Y_\infty^{-1}=Y_f^{-1}+\lambda/x_f$ by extrapolating the constant temperature ratio, constant counts, and radiation-era scaling through the analytic tail (DS-G35).

## Illustrative abundance and radiation

<!-- CLAIMS: C-004 -->
Take $\alpha_d=0.1$, $x_f=25$, $\xi_f=0.5$, $g_*=g_{*s}=106.75$ and $Y_f=2Y_{\rm eq}(x_f)$ with $n_{\rm eq}=6(MT'/(2\pi))^{3/2}\exp(-x)$ at leading nonrelativistic order. The count of six includes three spins for each of two charges. Using today's visible entropy $s_0$ and critical density $\rho_{\rm crit}$, $\Omega_Z h^2=M Y_\infty s_0/(\rho_{\rm crit}/h^2)$, where $\Omega_Z$ is the zeugon fraction of the critical density and $h=H_0/(100\,{\rm km\,s^{-1}\,Mpc^{-1}})$ with $H_0$ the present Hubble rate. Matching $0.120$ in this prescription gives $M\simeq 8.86\,{\rm TeV}$ and $Y_\infty\simeq4.94\times10^{-14}$. At $x_f$ the equilibrium rate $\Gamma_{\rm eq}=n_{\rm eq}\sigma_{\rm eff}$ is about $35.3 H$ and the discarded inverse term is initially one quarter of the forward term. This is a benchmark for the matching approximation (DS-G36). [Planck target](https://arxiv.org/abs/1807.06209) and [PDG conversion constants](https://pdg.lbl.gov/2021/reviews/rpp2021-rev-astrophysical-constants.pdf).

<!-- CLAIMS: C-005 -->
After electron-positron annihilation, assume that the residual massless vector has two thermal polarizations at temperature $T_A$ and take the ideal neutrino-to-photon ratio $T_\nu/T_\gamma=(4/11)^{1/3}$. The vector contributes $\Delta N_{\rm eff}=(8/7)(11/4)^{4/3}(T_A/T_\gamma)^4$ when its energy density is expressed in units of one standard neutrino species. An independently chosen late ratio $T_A/T_\gamma=0.5$ gives $\Delta N_{\rm eff}\simeq0.2752$. The calculation supplies no entropy history relating the two temperature ratios (DS-G37).

<!-- CLAIMS: C-006 -->
The freeze-out epoch and temperature ratio have been prescribed. Coulomb enhancement, bound-state formation, additional reactions, entropy transfer, structure evolution, and observational viability are NOT COMPUTED in this benchmark.
