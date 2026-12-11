# Closed paired-block screening and pair-breaking threshold in SL2.2

## Quadratic model and Euclidean loop

<!-- CLAIMS: C-001 -->
Use a flat, zero-temperature two-component Nambu block for a pair of fermions of charges $+g_d,-g_d$, with a real prescribed neutral gap $\Delta>0$. Here $g_d$ is the residual Abelian coupling. For one Fermi-surface direction, linearize the dispersion in energy $\xi$ with speed $v_F$. The inverse propagator is $G^{-1}=i\omega I_2-\xi\tau_3-\Delta\tau_1$. Here $\omega$ is the Euclidean loop frequency, $I_2$ the identity, and $\tau_1,\tau_3$ Pauli matrices acting on the particle and the opposite constituent's hole. Both Nambu components have the same residual charge. The normalized density insertion is $I_2$ and the spatial current insertion is $v_F\hat{\boldsymbol p}\tau_3$, for unit Fermi direction $\hat{\boldsymbol p}$. Write $\chi_N=2g_d^2 D$ and $K_{\rm dia}=\chi_N v_F^2/3$, where $D$ is the Fermi-surface density of states of one normal component. The second quantity is the matched diamagnetic contribution (DS-B91, DS-B92, DS-B93).

<!-- CLAIMS: C-002 -->
For Euclidean transfer frequency $\nu$ and spatial magnitude $q$, set $d=v_Fqx$, where $x$ is the cosine between the Fermi direction and the spatial transfer. Use $P=(\omega,\xi)$ and $Q=(\nu,d)$ for Euclidean vectors in the frequency and radial-energy plane. The density fermion loop has propagators at $P\pm Q/2$. After including the fermion-loop sign and factoring out the trace multiplicity two, its numerator is $\omega^2-\xi^2+(d^2-\nu^2)/4-\Delta^2$. Subtract the loop at $Q=0$ to fix the zero-momentum Ward normalization. With the symmetric routing, the difference decays as $|P|^{-4}$ at large two-dimensional loop radius. Contributions of finite shifts at the common cutoff boundary vanish because the unshifted terms are at most order $|P|^{-2}$. The subtraction therefore represents the same finite density polarization obtained by performing the spectral frequency integral first (DS-B92, DS-B93).

<!-- CLAIMS: C-003 -->
Combine denominators with parameter $u\in[0,1]$, write $\beta=u(1-u)$ and $Q^2=\nu^2+d^2$, and translate the centered loop variable. Rotational integration cancels the difference of the two squared loop components. The remaining numerator is $\beta(d^2-\nu^2)-\Delta^2$ with radial denominator $(|P|^2+\Delta^2+\beta Q^2)^2$. The two-dimensional radial integral with measure $d\omega\,d\xi/(2\pi)$ gives $1/[2(\Delta^2+\beta Q^2)]$. Subtraction then yields the density response of this direction divided by $\chi_N$,
$$
 \frac{\chi_{\rho,x}}{\chi_N}=d^2\int_0^1 \frac{\beta\,du}{\Delta^2+\beta Q^2}.
$$
The mixed-loop tensor is unnecessary for evaluating this scalar and the diagonal current response (DS-B92, DS-B93).

## Closed Euclidean screening

<!-- CLAIMS: C-004 -->
Define $w=v_Fq/(2\Delta)$, $\alpha=\nu/(2\Delta)$, and $H(s)=\int_0^1 (1-t^2)/[1+s(1-t^2)]\,dt$. For $s>0$, $H(s)=[1-\operatorname{arsinh}\sqrt{s}/\sqrt{s(1+s)}]/s$, with $H(0)=2/3$. Here $\operatorname{arsinh}$ is the inverse hyperbolic sine. Using $s=\alpha^2+w^2x^2$ and the current projector identity from the same quadratic action gives
$$
 \frac{\chi_\rho}{\chi_N}=\int_0^1 w^2x^2 H(s)\,dx,\qquad
 \frac{K_T}{K_{\rm dia}}=\frac{3\alpha^2}{2}\int_0^1 (1-x^2)H(s)\,dx .
$$
$K_T$ is the transverse response of one polarization after the matched diamagnetic subtraction. In the longitudinal component the angular weight is $x^2$ with prefactor $3\alpha^2$, giving $K_L=\nu^2\chi_\rho/q^2$ for $q>0$. At $w=2$ and $\alpha=1$ the closed formula gives $\chi_\rho/\chi_N\simeq0.267379$ and $K_T/K_{\rm dia}\simeq0.299672$. Rust verified these expressions against direct two-band loop integration (DS-B92, DS-B93).

## Positive-frequency absorption

<!-- CLAIMS: C-005 -->
Continue the positive Euclidean density convention by replacing $\nu$ with $-i(\omega_{\rm R}+i0^+)$, where $\omega_{\rm R}>0$ is real external frequency. Write $z=\omega_{\rm R}/(2\Delta)$ and $\sigma=z^2-w^2x^2$. A direction with $wx\ne0$ first contributes when $\sigma>1$, because the denominator has real simple roots in $u$ at $\Delta^2+\beta[d^2-\omega_{\rm R}^2]=0$. The positive imaginary part in this sign convention is $\pi w^2x^2/[2\sigma^{3/2}\sqrt{\sigma-1}]$ for that direction, normalized by $\chi_N$. It is zero below its threshold (DS-B93).

<!-- CLAIMS: C-006 -->
For fixed $w>0$ set $A=z^2-1>0$. Substituting $x=\sqrt A\sin\theta/w$ into the angular mean removes the square-root endpoint. With $\theta_{\max}=\arcsin(\min\{1,w/\sqrt A\})$, the total absorptive density divided by $\chi_N$ is
$$
 \frac{\pi A}{2w}\int_0^{\theta_{\max}}
 \frac{\sin^2\theta}{(1+A\cos^2\theta)^{3/2}}\,d\theta .
$$
It vanishes for $z\leq1$. As $z$ approaches one from above at fixed $w>0$, the ratio to $z^2-1$ tends to $\pi^2/(8w)$. The figure shows this onset at three transfers. These closed functions describe the cutoff-free loop in the fixed-gap, linearized quadratic model and use its specified vertices. The nonlinear microscopic gap and the interacting transverse vertex are NOT COMPUTED here (DS-B93).
