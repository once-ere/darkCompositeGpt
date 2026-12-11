# Finite-transfer transverse screening at the continuum Yukawa saddle

<!-- CLAIMS: C-001 -->
Use a balanced zero-temperature gas with mass $m_f=3$, band chemical potential $\mu_R=0.7356548841607255$, and dispersion $\xi_k=k^2/(2m_f)-\mu_R$. Let $\Delta(k)$ be the real continuum $s$-wave gap from the instantaneous attractive kernel $v_s(k,p)=\sum_jg_j^2\ln[((k+p)^2+M_j^2)/((k-p)^2+M_j^2)]/(4kp)$ with $(g_j^2,M_j)=(4.2,1),(0.15,0.5)$. It solves $\Delta(k)=\int_0^\infty dp\,p^2v_s(k,p)\Delta(p)/(4\pi^2 E_p)$ with $E_p=\sqrt{\xi_p^2+\Delta(p)^2}$. Assume a fixed radial paired profile during transverse probing. This response includes the endpoint gauge phases via straight spatial Wilson links from the pair center. The selected transverse geometry fixes the center pair phase. The two constituents carry equal unit probe charge (DS-B71, DS-B72, DS-B74).

<!-- CLAIMS: C-002 -->
For the Fourier mode $e^{i q R_z}$ at pair center $\boldsymbol R$ and transverse source $A_x$, write $\boldsymbol q=q\hat z$ and $\boldsymbol k_\pm=\boldsymbol k\pm\boldsymbol q/2$. In the Nambu convention where the upper off-diagonal gap is $+\Delta$, the first Hamiltonian insertion is $-k_x I/m_f+i\tau_2 W_x$. Here $I$ is the identity and $\tau_2$ the second Pauli matrix. With derivatives acting on the relative momentum argument, the Wilson coefficient is $W_x=\int_0^{1/2}dt[\partial_x\Delta(\boldsymbol k+t\boldsymbol q)-\partial_x\Delta(\boldsymbol k-t\boldsymbol q)]$. The quadratic pair insertion is the mixed derivative of the gap with respect to $A_x(q)$ and $A_x(-q)$. It is
$$
B_{xx}(\boldsymbol k,q)=-\int_0^{1/2}(3t-1)H_x(t)\,dt
                        -\int_{1/2}^1(1-t)H_x(t)\,dt,
\qquad
H_x(t)=\partial_x^2\Delta(\boldsymbol k+t\boldsymbol q)
       +\partial_x^2\Delta(\boldsymbol k-t\boldsymbol q).
$$
The weights result from reducing the product of the two straight Wilson integrals to a single integral. The second insertion is needed in addition to the first-vertex bubble (DS-B72, DS-B74).

<!-- CLAIMS: C-003 -->
Define Bogoliubov angles $\theta_\pm$ by $(\cos\theta_\pm,\sin\theta_\pm)=(\xi_{k_\pm},\Delta(k_\pm))/E_{k_\pm}$. For $d=(\theta_+-\theta_-)/2$ and $L=E_{k_+}+E_{k_-}$ the interband matrix element is $M=-k_x\sin d/m_f+W_x\cos d$. At imaginary-frequency magnitude $\Omega$ the response of this fixed-profile quadratic Hamiltonian is
$$
\begin{aligned}
n&=\int \frac{d^3k}{(2\pi)^3}\left(1-\frac{\xi_k}{E_k}\right),\\
K_T&=\frac{n}{m_f}-\int\frac{d^3k}{(2\pi)^3}
\left[\frac{2M^2 L}{L^2+\Omega^2}
       +\frac{\Delta(k)}{E_k} B_{xx}(\boldsymbol k,q)\right],\\
D_T&=\left[\frac{q^2+\Omega^2/c_T^2}{4\pi e_d^2}+K_T\right]^{-1}.
\end{aligned}
$$
The last term in the integral is the second-order pair insertion, with its sign from the negative-energy occupied branch. The Maxwell parameters are $c_T=4$ and $e_d^2=0.15$. At $q=0$ the interband matrix element and the quadratic Wilson term vanish, and the transverse limit returns $n/m_f$ (DS-B73, DS-B74).

<!-- CLAIMS: C-004 -->
The loop frequency is integrated analytically. The gap and all response integrals include the unbounded radial interval by splitting at $k_F=\sqrt{2m_f\mu_R}$ and mapping $k=k_F+x/(1-x)$ above it. Rust checks three radial and angular resolutions and three gap-interpolation spacings. At $q=0.8$, $\Omega=0.6$ the finest Rust values are $K_T=0.09124248$ and $D_T=2.258817$. Independent Wolfram quadrature gives $0.09124036$ and $2.258828$. The positive signed correction to $K_T$ from the quadratic pair term is approximately $4.79\times10^{-6}$ there. The transverse irreducible vertex of the microscopic dark gauge action, fluctuation feedback from a dynamical transverse propagator into the frequency-dependent saddle, and the full dark gauge continuum remain **NOT COMPUTED** (DS-B74).
