# Thermal abundance of a charged vector in a broken dark SU(2) sector

# Candidate and scope

<!-- CLAIMS: C-001 -->
A real adjoint Higgs field breaks the internal group $\mathrm{SU}(2)_d$ to an unbroken $\mathrm U(1)_d$. A vacuum expectation value $v_d$ along the third generator gives mass $M=g_d v_d$ to $Z^\pm_\mu=(A_\mu^1\mp iA_\mu^2)/\sqrt2$, where $g_d$ is the gauge coupling and $A_\mu^a$ are the gauge potentials. The vectors have residual charges $\pm1$ in units of $g_d$. The third gauge boson, denoted $\gamma_d$, is a massless dark photon, and the radial Higgs excitation is neutral. We call the charged vectors zeugons. Charged-vector dark matter from a broken internal gauge group has been studied previously. Here the new calculation concerns the projected thermal history and the separate matter-channel comparison (DS-G07, DS-G11). [@ChaffeyTanedo; @Baek].

<!-- CLAIMS: C-002 -->
A vectorlike Dirac adjoint has charges $-1,0,+1$ and common mass $m_d$ in the unsplit benchmark. The two elementary channels for $Z^+$ are $\psi_0+\bar\psi_{-1}$ and $\psi_{+1}+\bar\psi_0$. Here $\psi_q$ has charge $q$ and its antiparticle $\bar\psi_q$ has charge $-q$. Both final states carry charge $+1$. The negative vector has the conjugate channels. The two elementary channels close for $M\le2m_d$. With $m_d=5M$ the charge and elementary mass ordering protect the vector in the displayed spectrum. A lighter charged state from outside that spectrum would change this conclusion. The calculation assumes a charge-symmetric initial gas, so opposite charges can annihilate despite elementary stability (DS-G29, DS-G30).

# Annihilation and capture

<!-- CLAIMS: C-003 -->
In units $\hbar=c=1$ let $\alpha_d=g_d^2/(4\pi)$ and let $v$ be the relative speed. At threshold, the two charged-vector exchange diagrams and the gauge contact term give a polarization-summed squared amplitude of $152g_d^4$. The final-photon Ward identities require the sum of all three diagrams. Averaging over the nine incoming polarization pairs and including the identical-final-particle factor yields the opposite-charge annihilation rate (DS-G31, DS-G32, DS-G33).
$$
(\sigma_{\rm ann}v)_0=\frac{38\pi\alpha_d^2}{9M^2}.
$$

<!-- CLAIMS: C-004 -->
The attractive Coulomb potential multiplies this rate by $S(\zeta)=2\pi\zeta/(1-e^{-2\pi\zeta})$ with $\zeta=\alpha_d/v$. For electric-dipole capture into the ground state, the same potential gives $E_B=M\alpha_d^2/4$ for the binding energy of the pair. In units of $\pi\alpha_d^2/M^2$ the vacuum capture rate is (DS-G32, DS-G33, DS-G87, DS-G88)
$$
S(\zeta)\frac{512\zeta^4}{3(1+\zeta^2)^2}
\exp[-4\zeta\arctan(1/\zeta)].
$$

<!-- CLAIMS: C-005 -->
Stimulated emission and ionization use $T_d$, while the forward relative-velocity average uses $T_Z$. We infer the ionization rate $\Gamma_{\rm ion}$ by thermal detailed balance. The retained ground-state multiplets have total spin $J=0,2$, statistical weights $(2J+1)/9$, and widths $\Gamma_0=3M\alpha_d^5/4$ and $\Gamma_2=4M\alpha_d^5/5$ into dark photons. Eliminating the ground-state populations in the quasi-steady approximation weights capture with $\sum_{J=0,2}(2J+1)\Gamma_J/[9(\Gamma_J+\Gamma_{\rm ion})]$. Excited levels and the spin-one multiplet are outside the bound-state inventory. The Coulomb overlap is taken from the leading nonrelativistic ground-state calculation (DS-G32, DS-G33, DS-G87, DS-G88). [@Capture].

# Coupled freeze-out and kinetic decoupling

<!-- CLAIMS: C-006 -->
Let $T_d$ and $T_\gamma$ be the dark-photon and visible bath temperatures, and let $T_Z$ be the kinetic temperature of the assumed Maxwellian vector gas. The initial ratio $T_d/T_\gamma$ is $0.5$ before the prescribed visible entropy releases. The two baths subsequently conserve entropy separately. The Hubble rate $H$ comes from the prescribed background, and the dilute vector gas does not feed heat back into the photon bath in this model. The Thomson cross section is $\sigma_T=8\pi\alpha_d^2/(3M^2)$, with dark radiation drag $\gamma=4\rho_d\sigma_T/(3M)$ for $\rho_d=\pi^2T_d^4/15$ (DS-G38, DS-G50, DS-G78).

<!-- CLAIMS: C-007 -->
Define $Y=(n_++n_-)/s_{\rm vis}$, where $n_\pm$ are the two charge densities and $s_{\rm vis}$ is the visible entropy density. Use $x=M/T_d$, $w=\log(T_Z/T_d)$ and $u=(\lambda Y)^{-1}$, where $\lambda$ is the dimensionless Boltzmann normalization at the initial entropy ratio. The reaction coefficient for the total population is half the coefficient for a single opposite-charge pair, since $n_+=n_-=n/2$ and each reaction removes two vectors. Denote by $F_0$ the forward annihilation-plus-effective-capture average in units of $(\sigma_{\rm ann}v)_0$, and by $F_2$ its relative-energy moment with weight $z^2$ for $z=v\sqrt{M/T_Z}/2$. Let $F_{\rm eq}$ be the same normalized rate at $T_Z=T_d$, $Y_{\rm eq}$ the total Maxwell equilibrium yield, and $\mathcal F$ the dimensionless expansion and entropy factor. The implemented system is (DS-G78, DS-G85, DS-G87)
$$
\begin{aligned}
\frac{du}{d\log x}&=\frac{\mathcal F}{x}
  [F_0-F_{\rm eq}(\lambda Y_{\rm eq}u)^2],\\
\frac{dw}{d\log x}&=-1+2(\gamma/H)(e^{-w}-1)
  +\frac{\mathcal F}{3xu}(\tfrac32F_0-F_2).
\end{aligned}
$$

<!-- CLAIMS: C-008 -->
For reproducibility, $\lambda=\sqrt{\pi g_{s,i}/45}\,M_{\rm Pl}(19\pi\alpha_d^2/9)/(\xi_i M)$ with $g_{s,i}=106.75$, $\xi_i=0.5$, and $M_{\rm Pl}=G_N^{-1/2}$. The factor is $\mathcal F=(g_s/g_{s,i})(\xi_i/\xi)\sqrt{g_{s,i}/g_{\rm tot}}$, where $\xi=T_d/T_\gamma$, $g_s$ is the visible entropy count, and $\rho_{\rm tot}=\pi^2g_{\rm tot}T_\gamma^4/30$. The number integration starts at $x=14$ in chemical equilibrium and uses the prescribed entropy interpolation and expansion to today's photon temperature. The tight-coupling stage holds $w$ at zero until $\gamma/H=500$, when kinetic integration begins with its leading tight-coupling offset. The inverse number term is dropped at $x\ge100$. The energy correction is included in the late kinetic stage. Momentum redistribution through capture followed by reionization is omitted. Additional annihilation channels, including pairs of radial Higgs excitations when kinematically open, are outside the model (DS-G78, DS-G85, DS-G87).

# Results and candidate comparison

<!-- CLAIMS: C-009 -->
Set $\alpha_d=0.1$ and fit the abundance to $\Omega_Zh^2=0.120$, where $\Omega_Z$ is the vector density in units of critical density and $h$ is the Hubble constant in units of $100\,\mathrm{km\,s^{-1}\,Mpc^{-1}}$. The Planck base-cosmology density sets the target. The conversion used is $\Omega_Z h^2=\frac{2891.2}{1.053672\times10^{-5}}\,M Y$, with $M$ in GeV. With direct Coulomb-enhanced annihilation and the energy moment, the mass fit is $17.2044\,\mathrm{TeV}$. Inclusion of ground-state capture gives $19.3917\,\mathrm{TeV}$ and late yield $2.25524\times10^{-14}$. With capture omitted at the latter mass the density is $0.15180$. At $x=30000$ and $T_Z=T_d$, the effective capture rate divided by the direct annihilation rate is $0.4892433$. This separate bath-locked check tests the thermal rate integration. These are outputs of the specified one-channel thermal model (DS-G85, DS-G87, DS-G88). [@Planck].

<!-- CLAIMS: C-010 -->
The original identical-particle requirement imposes the same intrinsic parity on both spin-one-half constituents. For total angular momentum zero, their spin $S$ equals the orbital angular momentum $L$. Thus $S=0$ gives $L=0$ and even parity. Two species of opposite intrinsic parity permit odd parity at $S=L=0$, and a selected shell calculation gives a paired saddle. A production history and an absolute abundance for this pair have yet to be established (DS-G13, DS-G14, DS-B28, DS-B29).

<!-- CLAIMS: C-011 -->
The neutral particle–antiparticle contact benchmark with a $1\,\mathrm{TeV}$ proper-time cutoff gives a pole at $531.433\,\mathrm{GeV}$ below the two-fermion threshold. In its stated matching prescription the pole has a two-dark-photon partial width of $0.34327\,\mathrm{GeV}$, excluding it as a long-lived relic within that benchmark. The homogeneous vacuum contribution is a separate density with an independent normalization (DS-G99a, DS-G99b, DS-G99c).

# Interpretation

<!-- CLAIMS: C-012 -->
The charged vector is the closest of these candidates to an abundance calculation with a defined reaction network. The change in the fitted mass quantifies the effect of the retained capture channel at fixed coupling and fixed background. A general viability claim requires the full reaction inventory, including possible magnetic monopoles of the adjoint breaking, and the evolution of perturbations and long-range dark-sector scattering. The assumptions on the initial temperature ratio and charge symmetry enter the fit directly. The compact calculation does not depend on a completed microscopic noncompact gravity sector (DS-G87, DS-G88). [@Monopoles].
