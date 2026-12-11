# Momentum and frequency dependence of the projected SL2.2 gap

## Model and transfer variables

<!-- CLAIMS: C-001 -->
Consider two fermions with equal mass $m=3$ and opposite charges of magnitude $g=0.4$ at zero temperature. Here the model is flat and isotropic, meaning no spatial direction is distinguished. Set the Fermi momentum $k_F=2$, the Fermi velocity $v=k_F/m$ and the one-species density of states $D=mk_F/(2\pi^2)$. The density of states counts single-particle states per volume and per energy in the shell approximation. The energy relative to the Fermi surface is $\xi=(p^2-k_F^2)/(2m)$ for incoming momentum magnitude $p$. Use the fixed shell $|\xi|\le\Omega=0.1$. Label the outgoing momentum magnitude $k$ by its energy $\xi_o=(k^2-k_F^2)/(2m)$ in the same shell. Let $\nu$ and $\omega$ be the incoming and outgoing Euclidean frequencies. The gap $\Delta(\xi,\nu)$ is the real off-diagonal coefficient in the quadratic particle–hole inverse propagator. Write $a=\Delta(0,0)>0$ and take $\Delta$ even in frequency (DS-B99a, DS-B99b, DS-B99d).

<!-- CLAIMS: C-002 -->
The transferred Euclidean frequency is $\eta=\nu-\omega$. The squared spatial momentum transfer $s=q^2$ lies between $(k-p)^2$ and $(k+p)^2$ when averaging over the angle of the two momenta. For each transfer use the conserving Fermi-surface polarization with trial gap $\Delta(0,\nu)$, where zero denotes the energy on the Fermi surface. Let $\chi$ be its density susceptibility and $K_T$ its response in one spatial polarization perpendicular to the transfer. To specify the approximation, for internal response frequency $u$ set $u_\pm=u\pm\eta/2$, $A_\pm=\sqrt{u_\pm^2+\Delta(0,u_\pm)^2}$, $S=A_++A_-$ and $\boldsymbol n_\pm=(u_\pm,\Delta(0,u_\pm))/A_\pm$. Define angular integrals $F_j(z)=\int_0^1 x^j/(1+z^2x^2)\,dx$ for $j=0,2$ and $z=vq/S$. Then

<!-- CLAIMS: C-003 -->
$$
 \chi=2g^2D(vq)^2\int_0^\infty\frac{1-\boldsymbol n_+\cdot\boldsymbol n_-}{\eta^2 S}F_2(z)\,du,\qquad
 K_T=g^2Dv^2\int_0^\infty\frac{1-\boldsymbol n_+\cdot\boldsymbol n_-}{S}[F_0(z)-F_2(z)]\,du.
$$

<!-- CLAIMS: C-004 -->
The divided density response uses its limit at zero $\eta$. For the specified auxiliary Gaussian covariance $f(\eta)=0.7/[1+(\eta/0.15)^2]$, put $W_0=(s+\eta^2)^{-1}+f(\eta)$. The screened density and transverse covariances are $D_{00}=1/(s+\chi)$ and $W_T=W_0/(1+K_TW_0)$. The conditional transverse vertex multiplier is $1/(1+fK_T)$ (DS-B99, DS-B99d).

## Gap equation and numerical projection

<!-- CLAIMS: C-005 -->
Both the incoming energy and incoming frequency now enter the gap in the fermion denominator. The map to be matched by $\Delta(\xi_o,\omega)/a$ is

<!-- CLAIMS: C-006 -->
$$
 R(\xi_o,\omega)=\int_{-\Omega}^{\Omega}\frac{g^2D}{4kp}\,d\xi
 \int_{\mathbb R}\frac{d\nu}{2\pi}\frac{\Delta(\xi,\nu)/a}{\nu^2+\xi^2+\Delta(\xi,\nu)^2}
 \int_{(k-p)^2}^{(k+p)^2}\left(D_{00}+\frac{v^2}{2}W_T\right)ds .
$$

<!-- CLAIMS: C-007 -->
The factor $1/(4kp)$ comes from changing the solid-angle average to $ds$. The finite shell is part of this model. The internal frequencies and all transfers allowed by the shell remain in the integral (DS-B99a, DS-B99d).

<!-- CLAIMS: C-008 -->
The logarithmic forward singularity is at $\xi=\xi_o$ because $|k-p|=2m|\xi-\xi_o|/(k+p)$. The bound $D_{00}\le1/s$ and $W_T\le1/s+0.7$ gives an integrable logarithm in $\xi$. The profile is positive and bounded, which controls the frequency denominator near zero and gives an inverse-square bound at large internal frequency. The change of variables $\xi=\pm a\sinh u$ and $\nu=a\cosh u\tan\theta$ resolves the narrow pair denominator; the two signs of $\nu$ must both be included at nonzero $\omega$. For the outgoing-frequency limit $\omega\to\infty$ the screened density tends to $1/s$ and the transverse exchange tends to zero at fixed internal variables. The stated bounds justify the limit inside the integrals (DS-B99a, DS-B99d).

<!-- CLAIMS: C-009 -->
Use eleven outgoing energies and fourteen finite outgoing frequencies together with the value at infinite outgoing frequency. A node is a pair of outgoing variables where the equation is matched numerically. The gap ratio is linearly interpolated in the signed energy coordinate $\operatorname{arsinh}(\xi/a)$ and in the frequency coordinate $\log(1+|\nu|/a)$ between nodes. Above the last finite frequency the deviation from the stored limit decays as $|\nu|^{-2}$. The radial quadrature splits at all the queried outgoing energies to handle the forward logarithms. At each transfer frequency use the variable $\log s$. Its Jacobian changes the angular integrand to $s[D_{00}+(v^2/2)W_T]$. Interpolate this function over the union of required logarithmic intervals. Integrating the resulting piecewise linear function gives a reusable primitive for all outgoing energies. There is no fixed lower angular endpoint in the model or in this quadrature. A relaxed iteration updates the profile from the map and adjusts $a$ to make the central value unity in the normalized equation. The screening and conditional vertex are recomputed using the central row of each trial profile (DS-B99b, DS-B99d).

## Results and scope

<!-- CLAIMS: C-010 -->
The three grids gave central amplitudes $9.45$, $7.87$ and $7.28$ in units of $10^{-15}$. The calculation removes the auxiliary frequency and angular cutoffs. The finite shell remains, and the central gap still shows quadrature dependence. On the finest grid the largest absolute normalized residual at a fitted node is about $0.00032$. Among sixteen held-out energy–frequency pairs the largest absolute normalized residual is about $0.02385$, at $\xi_o=0.002$ and $\omega=0.42$. At $\omega=0$ the normalized gap is one at the Fermi surface, approximately $0.809$ at $\xi_o=-0.1$, and approximately $0.746$ at $\xi_o=0.1$. Wolfram independently reconstructs the stored profile. Its asymptotic ratios at $\xi_o=0$ and $0.012$ are $3.37594$ and $0.92966$, compared with the stored values $3.37659$ and $0.92823$. A sampled residual does not supply a uniform continuum error bound (DS-B99d).

<!-- CLAIMS: C-011 -->
![The computed energy dependence of the gap across the shell at three outgoing frequencies.](sl2_energy_frequency_gap_figure.pdf)

<!-- CLAIMS: C-012 -->
The energy dependence enters the gap map while the polarization remains a Fermi-surface approximation. The spatial anomalous gauge vertices generated by the full energy-dependent gap belong to a different closure of the polarization. The unrestricted microscopic vertex equation and the interacting gravitational continuum remain open (DS-B99c, DS-B99d).
