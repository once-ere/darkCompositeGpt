# A cutoff-free bound for frequency-dependent SL2.2 pairing

## Linearized normal-gas equation

<!-- CLAIMS: C-001 -->
Take two equal-mass fermion species of opposite intrinsic parity on a fixed flat background. Work in units $\hbar=c=k_{\rm B}=1$, with $c$ the vector propagation speed and $k_{\rm B}$ Boltzmann's constant. Let $m_f$ be the fermion mass, $k_F>0$ the common Fermi momentum, $\mu=k_F^2/(2m_f)$ the chemical potential, and $\xi_p=p^2/(2m_f)-\mu$ the energy relative to $\mu$ at radial momentum $p>0$. For temperature $T>0$, the fermion frequencies are $\omega_n=(2n+1)\pi T$ for integer $n$. Use the angle-independent mixed-species spin-singlet pairing channel. In the charge-zero sector let the two amplitudes be the symmetric pair of weight $+1$ and $-1$ constituents, and the neutral pair with its basis vector multiplied by $-1$ (DS-B83, DS-B85, DS-B89).

<!-- CLAIMS: C-002 -->
For radial momenta $k,p>0$ and frequency transfer $\nu=|\omega_n-\omega_j|$, take the attractive kernel in this basis to have diagonal entries $b_\nu(k,p),0$ and equal off-diagonal entries $\sqrt{2}a_\nu(k,p)$. These are the angle averages of the density interactions defined as follows. Write $q$ for the spatial momentum transfer, $g_d$ for the gauge coupling and $m_Z>0$ for the massive vector mass. In the diagonal use $g_d^2/[q^2+\chi(q,\nu)]$, with $\chi$ the prescribed nonnegative bare-current polarization of the zero-temperature normal gas. In the off-diagonal use $g_d^2/(q^2+m_Z^2+\nu^2)$. The proof also applies to instantaneous massive exchange, which drops $\nu^2$ from that denominator. These prescriptions are inputs to a normal-state closure. Define $K_\nu(k,p)$ as the matrix of these angular averages with the indicated charge factors. The linear equation for the two-component amplitude $\Delta_n(k)$ is
$$
\Delta_n(k)=(\mathcal K_T\Delta)_n(k)
 =\sum_{j\in\mathbb Z}\int_0^\infty
 K_{|\omega_n-\omega_j|}(k,p)\Delta_j(p)\,
 \frac{T p^2\,dp}{2\pi^2(\omega_j^2+\xi_p^2)} .
$$
The response is evaluated in the unpaired gas. There is no independently adjusted contact attraction in this closure (DS-B84, DS-B85, DS-B88, DS-B89).

## Momentum and Matsubara cutoff removal

<!-- CLAIMS: C-003 -->
Let $d\sigma_T(j,p)$ be the measure multiplying the kernel in the equation, including counting measure in $j$. The matrix kernel is symmetric upon exchanging both external and internal labels. Pointwise away from equal momenta, each exchange average is bounded by the unscreened Coulomb average
$$
b_{\rm C}(k,p)=\frac{g_d^2}{2kp}\log\frac{k+p}{|k-p|}.
$$
This follows by averaging $g_d^2/q^2$ over the polar cosine with mass-one measure. The bounding charge matrix is $M_{\rm ch}=\left(\begin{smallmatrix}1&\sqrt2\\\sqrt2&0\end{smallmatrix}\right)$. Write $w_T(p)\,dp$ for the sum of $d\sigma_T(j,p)$ over $j$. The fermion-frequency sum gives $w_T(p)=p^2\tanh(|\xi_p|/(2T))/(4\pi^2|\xi_p|)$, with the continuous extension at $\xi_p=0$. The hyperbolic tangent results by subtracting the even-integer terms from the full integer partial-fraction sum for the hyperbolic cotangent (DS-B85, DS-B89).

<!-- CLAIMS: C-004 -->
The operator acts on two square-integrable components with measure $d\sigma_T$. It is Hilbert–Schmidt, meaning its squared matrix kernel is integrable in the product of the measures. For the Coulomb envelope, sum both frequencies first, which replaces their weights by $w_T(k)w_T(p)$. Put $R=\max(k,p)$ and $z=\min(k,p)/R$. The squared angular factor is proportional to $R^{-4}[\log((1+z)/(1-z))/z]^2$. The bracket is bounded at $z=0$ and has an integrable square at $z=1$. The radial Jacobian is $R$, and the product of weights is $O(R^4)$ as $R\to0$ and bounded as $R\to\infty$. This proves integrability of the envelope. Restrictions to finitely many frequencies and a finite momentum interval converge in Hilbert–Schmidt norm, hence in operator norm, as both cutoffs are removed. The resulting cutoff-free operator contains the integrable forward logarithm (DS-B88, DS-B89).

## Uniform bound and the linear solution

<!-- CLAIMS: C-005 -->
The Schur bound uses a positive test function $h_i(p)=u_i/p$, where $u=(1,1/\sqrt2)$ is the charge-matrix eigenvector of eigenvalue two. For a symmetric nonnegative kernel, a uniform bound on $(\mathcal K_T h)_i(k)/h_i(k)$ bounds its operator norm. This follows from weighted Cauchy–Schwarz with the weight $h$. After summing the frequency measure, inserting $b_{\rm C}$ and scaling $p$ by $k_F$, the ratio is bounded by
$$
\frac{2 g_d^2 k_F}{8\pi^2\mu}
 \int_{-\infty}^{\infty}
 H_t(v)\log\coth\!\left(\frac{|v-\log(k/k_F)|}{2}\right)\,dv,
\quad
H_t(v)=\min\!\left(C_t,\frac1{2|\sinh v|}\right),
$$
where $v=\log(p/k_F)$, $t=2T/\mu$, and $C_t=\sqrt{1+t}/t$. In fact the exact thermal weight after scaling is bounded by $\min(e^v/t,1/(2|\sinh v|))$. Its first argument suffices up to $p/k_F=\sqrt{1+t}$, and its second argument decreases above that point. This gives the stated even envelope. Both functions of the convolution are even and decrease away from zero. Writing them as integrals of indicators of centered intervals shows that the largest overlap occurs when their centers coincide (DS-B89).

<!-- CLAIMS: C-006 -->
At the maximum, put $x=\tanh(v/2)$ for $v>0$. The two arguments of $H_t$ cross at $x_0=e^{-\ell}$, where $\ell=\operatorname{arsinh}(2 C_t)$ and $\operatorname{arsinh}$ is the inverse hyperbolic sine. Integrating the tail $x_0\leq x<1$ gives $\ell^2/2$. In the core $0<x<x_0$ bound $1/(1-x^2)$ by $1/(1-x_0^2)$. Since $4 C_t x_0=1-x_0^2$, this gives a core bound of $1+\ell$. The resulting cutoff-free estimate is
$$
\|\mathcal K_T\|\ \leq\ 
\frac{2g_d^2 k_F}{8\pi^2\mu}\left(1+\ell+\frac{\ell^2}{2}\right).
$$
The calculation checks the core independently by quadrature (DS-B89).

<!-- CLAIMS: C-007 -->
For $m_f=3$, $k_F=2$, and $g_d=0.4$, the norm bound at $T=0.006$ is below $0.257$. Therefore the homogeneous linear equation has only the zero square-integrable solution at that temperature, with all momenta and frequencies retained. The bound equals one at approximately $1.01427\times10^{-5}$ and decreases with increasing $T$, so all temperatures above that threshold are excluded for a linear instability in this closure. The threshold is where the estimate stops giving an exclusion. The figure plots the bound. A self-consistent ordered-state gap, screened propagator and dressed transverse vertex are NOT COMPUTED by this normal-state calculation (DS-B89).
