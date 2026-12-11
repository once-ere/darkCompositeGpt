# Conserving response of a neutral SL2.2 gap that depends on frequency

## Gauge completion of the quadratic paired block

<!-- CLAIMS: C-001 -->
Use the Euclidean two-component particle–hole block built from a particle of one species and a hole of the oppositely charged species. Both entries have the same Abelian charge. Factor that charge out of the vertex. Let $I$ be the two-dimensional identity and $\tau_1,\tau_3$ the first and third Pauli matrices. For internal Euclidean frequency $\nu$ and energy $\xi$ measured normal to the Fermi surface, prescribe
$$
 G^{-1}(\nu,\xi)=i\nu I-\xi\tau_3-\Delta(\nu)\tau_1.
$$
Here $G$ is the paired propagator and $\Delta(\nu)$ is a positive, smooth, even auxiliary gap profile. The calculation assumes linear normal dispersion with Fermi velocity $v$ and constant density of states in the response loop. Make the time-nonlocal gap term gauge covariant by inserting the Abelian Wilson line, the exponential of the integral of the temporal gauge field, along the time interval between the two fields at the same spatial position. This supplies both the linear temporal vertex and its quadratic contact vertex (DS-B93, DS-B97).

<!-- CLAIMS: C-002 -->
For external frequency $\eta$, momentum magnitude $q$, and polar cosine $x$ between the direction of the patch and the momentum, put $\nu_\pm=\nu\pm\eta/2$ and $\delta=vqx/2$. Define $\Delta_\pm=\Delta(\nu_\pm)$ and $G_\pm^{-1}=G^{-1}(\nu_\pm,\xi\pm\delta)$. The temporal vertex is $\Gamma^0=I+i(\Delta_+-\Delta_- )\tau_1/\eta$. The quotient has its derivative limit at $\eta=0$. With this convention the exact vertex contraction is
$$
 i\eta\Gamma^0-2\delta\tau_3=G_+^{-1}-G_-^{-1}.
$$
The spatial vertex is $v\hat{\boldsymbol k}\tau_3$ for patch unit vector $\hat{\boldsymbol k}$ because the gap kernel is local in space. Gauge differentiation includes the quadratic contact term from the temporal Wilson line. The density response below is reconstructed from the spatial longitudinal response by the Ward identity for the full gauge variation (DS-B97).

## Patch integral and removal of the internal frequency cutoff

<!-- CLAIMS: C-003 -->
Put $A_\pm=\sqrt{\nu_\pm^2+\Delta_\pm^2}$ and $\boldsymbol n_\pm=(\nu_\pm,\Delta_\pm)/A_\pm$. The spatial trace uses two $\tau_3$ insertions. Denote $D_\pm=(\xi\pm\delta)^2+A_\pm^2$. Then
$$
 \int_{-\infty}^\infty\frac{d\xi}{D_+D_-}=\frac{\pi(A_++A_-)}{A_+A_-[(A_++A_-)^2+4\delta^2]}.
$$
This follows by convolution of the two Lorentzian functions in $\xi$. To integrate the trace numerator, write $2(\xi^2-\delta^2)=D_++D_--(A_+^2+A_-^2+4\delta^2)$. The integral of $(\xi^2-\delta^2)/(D_+D_-)$ is therefore $A_+A_-$ times the integral displayed above. With the static normal-state contact subtraction of the linearized patch and the two-component trace normalized by one half, the dimensionless spatial patch response is
$$
 J(\eta,\delta)=\int_{-\infty}^\infty\frac{(A_++A_-)\bigl(1-\boldsymbol n_+\cdot\boldsymbol n_-\bigr)}{2[(A_++A_-)^2+4\delta^2]}\,d\nu.
$$
Equivalently, one may subtract the $\eta=0$ trace at the same momentum before the energy integral. Its $\xi$ integral is zero for each $\nu$ because $A_+A_-=\nu^2+\Delta(\nu)^2$ there. This subtraction fixes the static patch current to zero. For the rational gap below the difference of the normalized vectors is $O(|\nu|^{-2})$ at fixed transfer. The combined integrand is $O(|\nu|^{-5})$, with the extra powers coming from $1-\boldsymbol n_+\cdot\boldsymbol n_-=|\boldsymbol n_+-\boldsymbol n_-|^2/2$. The internal frequency integral is convergent without a cutoff (DS-B93, DS-B97).

<!-- CLAIMS: C-004 -->
Write $A=\sqrt{\nu^2+\Delta(\nu)^2}$ and $\Delta'$ for the derivative with respect to $\nu$. The formula for the ratio that remains finite at zero frequency and fixed spatial transfer is
$$
 \lim_{\eta\to0}\frac{J(\eta,\delta)}{\eta^2}=\int_{-\infty}^\infty\frac{[\Delta(\nu)-\nu\Delta'(\nu)]^2}{8A^3(A^2+\delta^2)}\,d\nu .
$$
It follows by differentiating the two-dimensional unit vector and using its squared difference. The positive lower bound on the rational gap gives an integrable local bound near finite $\nu$. Its bounded tail and decaying derivative give an integrable bound at large $|\nu|$ uniformly for small $\eta$. For a constant gap $\Delta=a$, the formula at finite transfer reproduces $J=(\eta^2/4a^2)H((\eta^2/4+\delta^2)/a^2)$, with $H(z)=\int_0^1(1-y^2)/[1+z(1-y^2)]\,dy$. Both numerical implementations check this reduction (DS-B93, DS-B97).

## Screening and the conditional transverse vertex

<!-- CLAIMS: C-005 -->
For mass $m=3$, Fermi momentum $k_F=2$, and charge magnitude $g=0.4$, use $v=k_F/m$, density of states $D=mk_F/(2\pi^2)$ per component, $\chi_N=2g^2D$, and $K_{\rm dia}=\chi_N v^2/3$. The longitudinal spatial response is $\chi_N v^2\int_0^1 x^2J(\eta,vqx/2)\,dx$. The Ward identity fixes the density susceptibility $\chi$ from the longitudinal response. The transverse angular weight independently gives $K_T$:
$$
 \chi=\chi_N\int_0^1(vqx)^2\frac{J(\eta,vqx/2)}{\eta^2}\,dx,\qquad K_T=\frac32K_{\rm dia}\int_0^1(1-x^2)J(\eta,vqx/2)\,dx.
$$
Include the auxiliary Gaussian covariance $f=0.7/[1+(\eta/0.15)^2]$. The screened density covariance is $D_{00}=1/(q^2+\chi)$. For $W_0=1/(q^2+\eta^2)+f$, the total transverse covariance is $W_T=W_0/(1+W_0K_T)$ and the conditional transverse vertex multiplier is $Z_T=1/(1+fK_T)$ (DS-B93, DS-B94, DS-B97).

<!-- CLAIMS: C-006 -->
At $q=0.4$, take the profile $\Delta(\nu)=a[1+\nu^2/(b^2+\nu^2)]$ with $a=0.03$ and $b=0.06$ in model units. At $\eta=0$, the susceptibility is $0.0466510$ and the transverse spatial response is zero. At $\eta=0.09$, the susceptibility is $0.0370810$, the transverse response is $0.00376886$, and the multiplier is $0.9980639$. With a constant gap $a$ the corresponding values at $\eta=0.09$ are $0.0455520$, $0.00498138$, and $0.9974426$. The curves compare the screened covariances and the conditional multiplier for the two profiles (DS-B97).

<!-- CLAIMS: C-007 -->
![Gauge screening and the conditional transverse vertex for the two gap profiles.](sl2_temporal_gap_response_figure.pdf)

<!-- CLAIMS: C-008 -->
The gap profile and auxiliary covariance are specified as inputs to this calculation. Solving the nonlinear gap equation with this response, as well as deriving the microscopic gap, polarization and transverse vertex without the quadratic ansatz, remains NOT COMPUTED.
