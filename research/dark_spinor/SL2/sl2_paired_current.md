# Finite-momentum current screening in a neutral paired SL2.2 block

## Model and spectral factors

<!-- CLAIMS: C-001 -->
Use one two-component particle–hole block on flat geometry at zero temperature with a prescribed real gap $\Delta>0$. Two constituents of charges $+g_d$ and $-g_d$ pair, where $g_d$ is the residual Abelian gauge coupling. The particle and the opposite constituent's hole both have charge $+g_d$. Let $I_2$ be the identity and $\tau_1,\tau_3$ the first and third Pauli matrices. The inverse Euclidean propagator is $i\omega I_2-\xi\tau_3-\Delta\tau_1$, with frequency $\omega$ and energy $\xi$ relative to the Fermi surface. Linearize the dispersion with Fermi speed $v_F$ and use constant density of states $D$ per normal component. In this quadratic model the normalized density and current vertices are $I_2$ and $v_F\hat{\boldsymbol p}\tau_3$, respectively, where $\hat{\boldsymbol p}$ is the unit Fermi momentum direction. Both vertices are normalized by dividing by $g_d$ (DS-B91, DS-B92).

<!-- CLAIMS: C-002 -->
For spatial transfer of magnitude $q$ and Euclidean frequency $\nu$, let $x$ be the cosine of the angle between $\hat{\boldsymbol p}$ and the spatial transfer. Define $\delta=v_Fqx/2$, $\xi_\pm=\xi\pm\delta$, $E_\pm=\sqrt{\xi_\pm^2+\Delta^2}$, and $E_\Sigma=E_++E_-$. Define $C_\rho$ and $C_j$ to be twice the interband projector traces for density and current with the velocity removed. Matrix multiplication gives
$$
 C_\rho=1-\frac{\xi_+\xi_-+\Delta^2}{E_+E_-},\qquad C_j=1-\frac{\xi_+\xi_--\Delta^2}{E_+E_-}.
$$
The zero-temperature frequency integral leaves only transitions between the occupied negative-energy band and the empty positive-energy band. The density polarization is
$$
 \chi_\rho(q,\nu)=g_d^2D\int_{\mathbb R}d\xi\int_{-1}^1\frac{dx}{2}\,\frac{C_\rho E_\Sigma}{\nu^2+E_\Sigma^2}.
$$
The paramagnetic current loop replaces $C_\rho$ with $C_j$ and adds the angular velocity factor. The squared velocity in the direction of transfer is $v_F^2x^2$. In one perpendicular direction its average over the azimuth is $v_F^2(1-x^2)/2$ (DS-B91, DS-B92).

## Static subtraction and dynamical current

<!-- CLAIMS: C-003 -->
Let $f(y)=y/\sqrt{y^2+\Delta^2}$ for real $y$. The static current integrand satisfies
$$
 \frac{C_j}{E_\Sigma}=\frac{f(\xi+\delta)-f(\xi-\delta)}{2\delta},
$$
with $f'(\xi)$ at $\delta=0$. This follows by multiplying the difference by $E_\Sigma$ and using $E_\pm^2=\xi_\pm^2+\Delta^2$. Its integral over the full real $\xi$ line is two for every finite $\delta$. The difference quotient is an average of translations of $f'$, whose integral is $f(+\infty)-f(-\infty)=2$. Hence the static current loop cancels the matched diamagnetic term $K_{\rm dia}=2g_d^2Dv_F^2/3$ at every $q$ in this linearized dispersion model (DS-B92).

<!-- CLAIMS: C-004 -->
Use $W_L=x^2$ and $W_T=(1-x^2)/2$ as the longitudinal and one-component transverse angular weights. Subtract the frequency-dependent paramagnetic loop from the matched diamagnetic term to get
$$
 K_{L,T}(q,\nu)=g_d^2Dv_F^2\int_{\mathbb R}d\xi\int_{-1}^1\frac{dx}{2}\,
 W_{L,T}\frac{C_j}{E_\Sigma}\frac{\nu^2}{\nu^2+E_\Sigma^2}.
$$
The notation $K_{L,T}$ means to insert $W_L$ for the longitudinal component or $W_T$ for the transverse component. The difference quotient decays as $|\xi|^{-3}$ for finite $q$, so both the separate static current and the subtracted response converge without a radial energy cutoff. The spectral form has already integrated the loop frequency. In a Coulomb-gauge quadratic probe action with unit propagation speed, the density and transverse propagators are $D_{00}=1/(q^2+\chi_\rho)$ and $D_T=1/(q^2+\nu^2+K_T)$ (DS-B91, DS-B92).

## Longitudinal identity and numerical comparison

<!-- CLAIMS: C-005 -->
For the density matrix element from an incoming negative-energy state to an outgoing positive-energy state, multiply by $E_\Sigma$ and use the two band eigenvalue equations. The result is the current matrix element with insertion $\tau_3$ multiplied by $2\delta$. Squaring gives $E_\Sigma^2 C_\rho=(2\delta)^2 C_j$. Substitution in the independently integrated longitudinal current gives $K_L=(\nu^2/q^2)\chi_\rho$ for $q>0$, the longitudinal two-point Ward relation. The transverse component retains its distinct angular weight (DS-B92).

<!-- CLAIMS: C-006 -->
Let $w=v_Fq/(2\Delta)$ and $\alpha=\nu/(2\Delta)$. At $w=2$ and $\alpha=1$, the normalized transverse and longitudinal responses $K_T/K_{\rm dia}$ and $K_L/K_{\rm dia}$ are approximately $0.299672$ and $0.200534$. The longitudinal response agrees with the density calculation through the Ward relation. The figure shows the responses at fixed $\alpha=1$ as $w$ varies. This calculation uses the specified quadratic current vertex and a fixed gap. It does not include finite-curvature corrections to the dispersion or determine an interacting transverse vertex or nonlinear gap (DS-B91, DS-B92).
