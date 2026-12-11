# Self-consistent gap, screening, and transverse vertex in a fixed-transfer SL2.2 projection

## Definition of the projection

<!-- CLAIMS: C-001 -->
Use two fermion species of equal mass $m_f=3$ and opposite residual Abelian charges, paired with a real, constant gap amplitude $\Delta>0$ at zero temperature. Take equal Fermi momenta $k_F=2$, flat geometry, and units in which the gauge propagation speed is one. The Fermi speed is $v_F=k_F/m_f$, and the density of states per normal component is $D=m_f k_F/(2\pi^2)$. Let $g_d=0.4$ be the magnitude of each gauge charge. Define the normal density scale $\chi_N=2g_d^2D$ and the matched diamagnetic scale $K_{\rm dia}=\chi_N v_F^2/3$. This projection fixes the spatial transfer at $q_\star=0.4$, takes longitudinal exchange at zero frequency, and samples transverse exchange at Euclidean frequency $\nu_\star=0.08$. A pairing shell $|\xi|\leq\Omega=0.1$ in energy $\xi$ relative to the Fermi surface defines the constant-gap equation (DS-B93, DS-B94).

<!-- CLAIMS: C-002 -->
For $s\geq0$ let $H(s)=\int_0^1 (1-u^2)/[1+s(1-u^2)]\,du$, where $u$ is an integration coordinate. Set $w=v_Fq_\star/(2\Delta)$ and $\alpha=\nu_\star/(2\Delta)$. The two polarizations used in the exchange are
$$
 \chi(\Delta)=\chi_N\int_0^1 w^2x^2 H(w^2x^2)\,dx,\qquad
 K(\Delta)=\frac32 K_{\rm dia}\int_0^1(1-x^2)\alpha^2 H(\alpha^2+w^2x^2)\,dx .
$$
The cosine $x$ describes the angle between a Fermi velocity and the probe. These are the full loop-frequency integrals of the quadratic neutral paired block. They are evaluated at the trial gap, at the fixed transfers of the projection (DS-B93, DS-B94).

## Gaussian transverse vertex and gap equation

<!-- CLAIMS: C-003 -->
The transverse sector uses a Maxwell amplitude $A$ with inverse bare propagator $M=q_\star^2+\nu_\star^2$ and an auxiliary amplitude $B$ with prescribed bare covariance $f=0.7/[1+(\nu_\star/0.15)^2]$. The coupling is $g_d(A+B)j_T$, where $j_T$ is the transverse fermion current with the charge removed. The Euclidean quadratic matrix in $(A,B)$ has diagonal entries $M+K$ and $f^{-1}+K$, and off-diagonal entries $K$. Inversion gives
$$
 Z_T=\frac{1}{1+fK},\qquad D_T=\frac{1}{M+Z_T K},\qquad
 W_T=\frac{1}{(M^{-1}+f)^{-1}+K}.
$$
Here $Z_T$ multiplies the bare current insertion in the conditional mean of $A+B$ at fixed $A$. The propagator $D_T$ is the covariance of $A$. Pair exchange uses the full covariance $W_T=Z_T^2D_T+fZ_T$ of $A+B$, including the conditional mean and conditional variance. For density exchange set $D_{00}=1/(q_\star^2+\chi)$. All four quantities are functions of $\Delta$ (DS-B80, DS-B94).

<!-- CLAIMS: C-004 -->
Define the attractive shell-reduced pairing strength as $\lambda(\Delta)=g_d^2D[D_{00}(\Delta)+\eta_{\rm ang}v_F^2 W_T(\Delta)]$, with fixed transverse angular weight $\eta_{\rm ang}=1/2$. Both gauge exchanges are taken attractive in this opposite-charge projection, with no independently adjusted contact coupling. The projected zero-temperature gap equation is
$$
 1=\lambda(\Delta)\int_0^\Omega\frac{d\xi}{\sqrt{\xi^2+\Delta^2}}
  =\lambda(\Delta)\operatorname{arsinh}(\Omega/\Delta).
$$
This replaces the transfer dependence of the gap equation by the specified representative values. The gap supplies both polarizations, and the inverse Gaussian kernel and its conditional vertex supply the next pairing strength (DS-B94).

## Existence and uniqueness in the projection

<!-- CLAIMS: C-005 -->
Since $0\leq\chi\leq\chi_N$ and $0\leq K\leq K_{\rm dia}$, replace each polarization by its upper or lower bound to obtain positive constants $\lambda_{\min}\leq\lambda(\Delta)\leq\lambda_{\max}$. Any positive root lies between $\Omega/\sinh(1/\lambda_{\min})$ and $\Omega/\sinh(1/\lambda_{\max})$. For the specified parameters this range lies in $[0.0038,0.015]$, and the gap-equation residual has opposite signs at those endpoints (DS-B94).

<!-- CLAIMS: C-006 -->
For each polarization, the integrand at positive gap equals its zero-gap weight times a factor of the form $c/(\Delta^2+c)$ for $c\geq0$. The magnitude of its derivative with respect to $\log\Delta$ is at most twice its deficit from the zero-gap integrand. To bound the deficits, define $J(y)=\operatorname{arsinh}(y)/(y\sqrt{1+y^2})$ for $y>0$ with $J(0)=1$. The static density deficit is at most $\chi_N\pi^2/(4w)$ because $\int_0^\infty J(y)\,dy=\pi^2/4$. That last integral follows by setting $y=\sinh t$ and integrating the positive exponential series for $t/\sinh t$. The transverse deficit is bounded by $K_{\rm dia}J(\alpha)$ since $J$ decreases and $\sqrt{\alpha^2+w^2x^2}\geq\alpha$. Evaluating both deficit bounds at the largest gap in the interval bounds the logarithmic derivatives of $D_{00}$ and $W_T$ by $0.234510$ and $0.042470$, respectively. The nonnegative logarithmic derivative of $\lambda$ is a positive weighted average of these derivatives. Meanwhile the magnitude of the decreasing logarithmic derivative of $\operatorname{arsinh}(\Omega/\Delta)$ is at least $0.249499$ on the interval. Thus their product is strictly decreasing there. The positive root is unique (DS-B94).

## Benchmarked solution

<!-- CLAIMS: C-007 -->
The self-consistent solution is $\Delta\simeq0.0044290492$. It gives $\chi\simeq0.0898431110$, $K\simeq0.0069205616$, $D_{00}\simeq4.0025118$, $D_T\simeq5.7705217$, and the conditional transverse vertex factor $Z_T\simeq0.9962425851$. Freezing the two polarizations at their zero-gap values instead gives $\Delta\simeq0.0040698480$ in the same gap equation. The figure shows the gap residual and the transverse vertex along the trial interval. The selected transfers, auxiliary covariance, angular weight and pairing shell are inputs of the projection. The unrestricted gap as a function of momentum and frequency and the microscopic transverse vertex beyond this Gaussian auxiliary-field prescription remain NOT COMPUTED (DS-B94).
