# Existence of a cutoff-free onset in the SL2.2 retarded density closure

## Linear equation and exchange

<!-- CLAIMS: C-001 -->
Work with equal-mass species of opposite intrinsic parity, at fixed flat geometry, in the angle-independent mixed-species spin-singlet channel. Take $\hbar=c=k_{\rm B}=1$, with vector propagation speed $c$ and Boltzmann constant $k_{\rm B}$. Let $T>0$ be the temperature, $m_f$ the fermion mass, $k_F$ the common Fermi momentum, $\mu=k_F^2/(2m_f)$, and $\xi_p=p^2/(2m_f)-\mu$ for momentum magnitude $p>0$. Fermion frequencies are $\omega_j=(2j+1)\pi T$ for $j\in\mathbb Z$. The pair components are the symmetric charged pair with individual weights $+1,-1$, and the neutral pair with its basis vector multiplied by $-1$. For momentum magnitudes $k,p$ and transfer frequency $\nu=|\omega_n-\omega_j|$, the pairing matrix $K_\nu(k,p)$ has diagonal entries $b_\nu,0$ and off-diagonal entries $\sqrt{2}a_\nu$. They are the polar-angle averages of $g_d^2/[q^2+\chi(q,\nu)]$ and $g_d^2/(\nu^2+q^2+m_Z^2)$, respectively. Here $g_d$ is the gauge coupling, $m_Z$ the massive-vector mass, $q$ the spatial transfer magnitude, and $\chi$ the prescribed zero-temperature density polarization. The linear map is
$$
(\mathcal K_T\Delta)_n(k)=\sum_{j\in\mathbb Z}\int_0^\infty K_{|\omega_n-\omega_j|}(k,p)\Delta_j(p)\,d\sigma_T(j,p),
\qquad d\sigma_T(j,p)=\frac{T p^2\,dp}{2\pi^2(\omega_j^2+\xi_p^2)} .
$$
A linear pairing onset is a value of $T$ at which the largest eigenvalue equals one (DS-B83, DS-B84, DS-B89, DS-B90).

## A trial lower bound

<!-- CLAIMS: C-002 -->
Write $\chi_0=g_d^2 N_{\rm ch}m_f k_F/\pi^2$ with $N_{\rm ch}>0$ the number of charged species components of spin degeneracy two. For loop momentum magnitude $l>0$, set $A=q^2/(2m_f)$ and $B=lq/m_f$. For $\nu>0$ the angular part of $\chi$ is $(2B)^{-1}\log[(\nu^2+(A+B)^2)/(\nu^2+(A-B)^2)]$. Its derivative in $\nu^2$ is $-2A/[(\nu^2+(A+B)^2)(\nu^2+(A-B)^2)]$. The static response is at most $\chi_0$. Indeed with $x=q/(2k_F)$ its normalized bracket is $1/2+(1-x^2)\log|(1+x)/(1-x)|/(4x)$. For $0<x<1$ use $\operatorname{artanh}x\le x/(1-x^2)$ by integration of the increasing integrand $1/(1-x^2)$. For $x>1$ the second term is negative. By continuity at $x=1$ and at zero frequency, this gives $0\leq\chi(q,\nu)\leq\chi_0$ (DS-B84, DS-B88, DS-B90).

<!-- CLAIMS: C-003 -->
Choose an energy width $0<E_\star<\mu$ and a frequency width $\Omega>0$. The trial function is constant on $|\xi_p|\le E_\star$ and $|\omega_j|\le\Omega$, and zero outside. Write $p_\pm=\sqrt{2m_f(\mu\pm E_\star)}$. Require $p_+-p_-<2p_-$ for the following positive lower bound. For $D>0$ let
$$
\mathcal V(D)=\frac{g_d^2}{4p_+^2}\log\frac{4p_-^2+D}{(p_+-p_-)^2+D}.
$$
On the trial support the angular integration range in $q^2$ contains $[(p_+-p_-)^2,4p_-^2]$. Also $4kp\leq4p_+^2$ and $\nu\leq2\Omega$. Hence $b_\nu\ge B_\star=\mathcal V(\chi_0)$ and $a_\nu\ge A_\star=\mathcal V(m_Z^2+4\Omega^2)$. Choose the trial components along the positive eigenvector of the constant lower matrix. Its eigenvalue is $\lambda_\star=(B_\star+\sqrt{B_\star^2+8A_\star^2})/2$. The Rayleigh quotient, meaning the quadratic form divided by the squared norm, is at least $\lambda_\star$ times the measure of the support (DS-B90).

<!-- CLAIMS: C-004 -->
For the complement of the frequency interval, the sum of $T/\omega_j^2$ is bounded by $1/[\pi(\Omega-\pi T)]$ if $\Omega>\pi T$. This follows by bounding midpoint values of the convex function $\omega^{-2}$ by interval averages on the positive frequency half-line and doubling. The full frequency sum of $T/(\omega_j^2+\xi^2)$ equals $\tanh(|\xi|/(2T))/(2|\xi|)$. Retain $8T\leq|\xi|\leq E_\star$ in its energy integral and bound the hyperbolic tangent below by $\tanh 4$. Since $p^2dp=m_f p\,d\xi$, the trial result is
$$
\lambda_{\max}(T)\geq
\lambda_\star\frac{m_f p_-}{2\pi^2}
\max\!\left\{0,\ \tanh(4)\log\frac{E_\star}{8T}
              -\frac{2E_\star}{\pi(\Omega-\pi T)}\right\}
$$
when $8T<E_\star$ and $\pi T<\Omega$. The finite support is a choice of test function. The operator itself retains every frequency and momentum (DS-B89, DS-B90).

## Crossing of the full linear operator

<!-- CLAIMS: C-005 -->
For each $T>0$ the symmetric operator is compact. To see this, the angular Coulomb envelope is $g_d^2\log[(k+p)/|k-p|]/(2kp)$, whose square is integrable after summing the pair weights over both frequencies. With $R=\max(k,p)$ and $q_0=\min(k,p)/R$, the square scales as $R^{-4}[\log((1+q_0)/(1-q_0))/q_0]^2$. The product of the summed radial densities is $O(R^4)$ at zero and bounded at infinity. The radial Jacobian is $R$ and the squared ratio factor is integrable in $0<q_0<1$. Multiply the kernel on each side by the square root of its measure density to put all temperatures on a common space. On each compact positive temperature interval each density is bounded by the lower-endpoint density times the ratio of the current temperature to the lower endpoint. Pointwise continuity of the kernels off the radial diagonal and the integrable squared envelope give continuity in operator norm. The largest eigenvalue is therefore continuous in $T$ (DS-B88, DS-B89, DS-B90).

<!-- CLAIMS: C-006 -->
For a high-temperature comparison set $t=2T/\mu$ and $\ell=\operatorname{arsinh}(2\sqrt{1+t}/t)$, with $\operatorname{arsinh}$ the inverse hyperbolic sine. The Schur upper bound is $[2g_d^2 k_F/(8\pi^2\mu)](1+\ell+\ell^2/2)$. Its construction uses the unscreened Coulomb envelope, a positive test function proportional to $1/p$, and the even decreasing logarithmic convolution in $v=\log(p/k_F)$. For $m_f=3$, $k_F=2$, $g_d=0.4$, $m_Z=0.8$, $N_{\rm ch}=4$, $E_\star=0.025$, and $\Omega=0.12$, this upper bound is about $0.837303$ at $T=\mu e^{-10}$. At $T=\mu e^{-60}$ the trial lower bound is about $1.039675$. Continuity proves at least one onset between those temperatures. More narrowly, the root of the trial lower bound and the root of the Schur upper bound give endpoints about $4.67257\times10^{-26}$ and $1.01427\times10^{-5}$, respectively, in model energy units. Both bounding functions decrease with increasing temperature on the domains used for the comparison. The largest eigenvalue therefore crosses one at least once in the closed bracket, and no crossing lies outside it. The figure plots the bounding functions against $z=\log(\mu/T)$. The actual crossing temperature, the nonlinear ordered-state gap, and self-consistent screening and transverse vertex are NOT COMPUTED here (DS-B89, DS-B90).
