# The projected SL2 gap equation at all Matsubara frequencies

## Propagators and transverse current correlation

<!-- CLAIMS: C-001 -->
Consider a balanced pair of fermion species in SL2.2 on a fixed flat coframe. Use dimensionless parameters. Let $T=0.006$ be the temperature, $q=0.8$ the magnitude of the spatial momentum transfer, and $\xi_Q=0.18$ the prescribed fermion energy relative to the chemical potential at one of the two momenta in the transverse current correlation function. The energy at the other momentum is $-\xi_Q$. The gap equation is projected onto zero energy relative to the chemical potential and the lowest positive fermionic Matsubara frequency. Its unknowns are the real anomalous self-energy $\phi$ and the positive coefficient $Z$ of the imaginary frequency in the inverse propagator. Both are constant within this finite-dimensional projection. Define the fermionic frequencies $\omega_n=(2n+1)\pi T$ and the bosonic frequencies $\nu_m=2\pi mT$ for $n,m\in\mathbb Z$. Write $I_2$ for the identity and $\tau_1,\tau_3$ for Pauli matrices on the two-component particle and hole space. At the two prescribed momenta the propagators are (DS-B80)
$$
G_\pm(i\omega_n)=\bigl(i\omega_n ZI_2-H_\pm\bigr)^{-1},
\qquad H_\pm=\phi\tau_1\pm\xi_Q\tau_3 .
$$

<!-- CLAIMS: C-002 -->
The current vertex in the particle and hole space is $I_2$. Let $K_d=0.25$ be the prescribed diamagnetic term and $c_\Pi=0.01$ the weight of the current correlation. Define the transverse polarization
$$
K_m=K_d+c_\Pi T\sum_{n\in\mathbb Z}
           \operatorname{tr}\!\bigl(G_+(i\omega_{n+m})G_-(i\omega_n)\bigr).
$$
The eigenvalues of $H_\pm$ are $\pm ZE$, where $E=\sqrt{\phi^2+\xi_Q^2}/Z$. For signs $s,t\in\{-1,1\}$ the two eigenprojectors are $P_{+,s}=(I_2+sH_+/(ZE))/2$ and $P_{-,t}=(I_2+tH_-/(ZE))/2$. Their product has trace $(1+st\chi)/2$, with $\chi=(\phi^2-\xi_Q^2)/(\phi^2+\xi_Q^2)$. Let $\mathbf{1}_{\{m=0\}}$ equal one when $m=0$ and zero otherwise, and let $\operatorname{sech}x=1/\cosh x$. Summing over all fermionic frequencies gives
$$
K_m=K_d+\frac{c_\Pi}{Z^2}\left[
-\frac{(1-\chi)2E\tanh(E/(2T))}{\nu_m^2+4E^2}
-\mathbf 1_{\{m=0\}}\frac{(1+\chi)\operatorname{sech}^2(E/(2T))}{4T}
\right].
$$
The equal-energy terms at $m=0$ use the derivative of the Fermi–Dirac occupation $n_{\mathrm F}(x)=(e^{x/T}+1)^{-1}$ at the two energies $\pm E$ (DS-B80).

<!-- CLAIMS: C-003 -->
Restrict $(\phi,Z)$ to the rectangle $[0.023,0.024]\times[1,1.01]$. Let $A_T$ be the Maxwell field amplitude and $b_T$ an auxiliary field amplitude, both transverse to the spatial transfer. Set $M_m=(q^2+\nu_m^2/c_\gamma^2)/(4\pi e_d^2)$ with propagation speed $c_\gamma=4$ and squared probe charge $e_d^2=0.15$. Let $f_m=0.7/[1+(\nu_m/0.15)^2]$ be the prescribed covariance of the uncoupled auxiliary field. The quadratic form in $(A_T,b_T)$ has matrix
$$
\mathcal M_m=
\begin{pmatrix}M_m+K_m&K_m\\K_m&K_m+1/f_m\end{pmatrix}.
$$
On this rectangle $M_m>0$, $f_m>0$, and $K_m>0$, so $\mathcal M_m$ is positive definite. Use the centered Gaussian distribution with precision matrix $\mathcal M_m$, meaning its covariance matrix is $\mathcal M_m^{-1}$. The fermion current couples to $A_T+b_T$. Let $W_m=\operatorname{Var}(A_T+b_T)$ and let $D_m=(\mathcal M_m^{-1})_{11}$ be the Maxwell covariance. Define $v_m$ by $\mathbb E[A_T+b_T\mid A_T]=v_m A_T$ under the corresponding Gaussian distribution. Inverting the matrix and taking the conditional mean gives (DS-B80)
$$
W_m=\frac{1}{(M_m^{-1}+f_m)^{-1}+K_m},\qquad
v_m=\frac{1}{1+f_mK_m},\qquad
D_m=\frac{1}{M_m+v_mK_m}.
$$

## Infinite sums and fixed-point bound

<!-- CLAIMS: C-004 -->
Define the two scalar summands $\mathcal A_n=\phi/[(Z\omega_n)^2+\phi^2]$ and $\mathcal N_n=Z\omega_n/[(Z\omega_n)^2+\phi^2]$. Both $W_n$ and these summands are functions of $(\phi,Z)$. The instantaneous pairing coefficient $g_0=2\phi_{\rm cal}/\tanh(\phi_{\rm cal}/(2T))$ is fixed by a gap $\phi_{\rm cal}=0.025$ in the absence of transverse exchange. Let $\lambda_T=0.0015$ be the positive coefficient multiplying the repulsive transverse term in the projected gap equation. Evaluate the equations at external frequency $\omega_0$. In the internal sum pair indices $n$ and $-n-1$. Define the map $\mathcal F(\phi,Z)=(\phi',Z')$ by (DS-B80)
$$
\begin{aligned}
\phi'&=\frac{g_0}{2Z}\tanh\!\left(\frac{\phi}{2TZ}\right)
    -\lambda_T T\sum_{n=0}^{\infty}(W_n+W_{n+1})\mathcal A_n,\\
Z'&=1+\frac{\lambda_T}{\pi}\sum_{n=0}^{\infty}(W_n-W_{n+1})\mathcal N_n .
\end{aligned}
$$
The solution satisfies $(\phi,Z)=\mathcal F(\phi,Z)$.

<!-- CLAIMS: C-005 -->
On $\phi\in[0.023,0.024]$ and $Z\in[1,1.01]$ one has $0.178<E<0.183$, $K_m>0.193$, and $W_m$ decreasing in $m\ge0$. Both $M_m^{-1}$ and $f_m$ decrease, and $K_m$ increases as the negative terms in the polarization decrease in magnitude. Set $b=2\pi T$ and $C_W=(4\pi e_d^2 c_\gamma^2+0.7(0.15)^2)/b^2$. For $m\ge1$, $W_m\le C_W/m^2$. Let $N\ge2$ be an integer. For the omitted paired indices $n\ge N$ the anomalous sum is bounded, with its prefactor, by $2\lambda_T T C_W\phi/[3b^2 Z^2(N-1)^3]$. In the normal sum, telescoping the positive differences bounds the omission by $\lambda_T C_W/(\pi b Z N^3)$. These bounds are uniform on the indicated rectangle (DS-B80, DS-B81).

<!-- CLAIMS: C-006 -->
Let $u_0=(0.02320073178666,1.00159591540854)$. The weighted norm is $\|(x,y)\|_\star=\max(|x|,|y|/5)$. On the rectangle above, $W_0<2.2$. With $a_0=0.126$, the derivatives of the transverse polarization obey
$$
|\partial_\phi K_m|\le\frac{0.017}{\nu_m^2+a_0},
\qquad
|\partial_Z K_m|\le\frac{0.023}{\nu_m^2+a_0}.
$$
For these bounds use $|1-\chi|\le2$, $|\partial_\phi\chi|<3$, $|\partial_\phi E|<0.134$, $|\partial_Z E|<0.183$, and $\operatorname{sech}^2(E/(2T))<10^{-12}$. In differentiating the opposite-energy term, the derivative with respect to $E$ of $2E/(\nu_m^2+4E^2)$ is bounded in absolute value by $2/(\nu_m^2+4E^2)$. Including the derivative of the Fermi–Dirac factor gives the bound $2.001/(\nu_m^2+a_0)$ on the derivative of $2E\tanh(E/(2T))/(\nu_m^2+4E^2)$. The term at $m=0$ from equal-energy projectors is included in the displayed bounds (DS-B81).

<!-- CLAIMS: C-007 -->
For either $a=\phi$ or $a=Z$, differentiation gives $\partial_a W_m=-W_m^2\partial_a K_m$ and $\sum_{m\ge0}(\nu_m^2+a_0)^{-1}\le a_0^{-1}+\pi/(2b\sqrt{a_0})<125.32$. Consequently $\sum_{m\ge0}|\partial_a W_m-\partial_a W_{m+1}|\le2\sum_{m\ge0}|\partial_a W_m|$. Also $|\mathcal N_n|<22$, $|\partial_\phi\mathcal N_n|<1250$, and $|\partial_Z\mathcal N_n|<22$. The gap derivatives use $T\sum_{n\in\mathbb Z}\mathcal A_n\le1/2$, $|\partial_\phi\mathcal A_n|\le\mathcal A_n/\phi$, and $|\partial_Z\mathcal A_n|\le2\mathcal A_n/Z$. Including the instantaneous term, the sums of absolute values in the two rows of the Jacobian in coordinates $(\phi,Z/5)$ are bounded by $0.428$ and $0.623$, respectively. The map is Lipschitz with constant $0.65$ on the closed weighted ball of radius $10^{-4}$ about $u_0$ (DS-B81).

<!-- CLAIMS: C-008 -->
Let $\mathcal F_N$ denote the map obtained by retaining internal indices $0\le n<N$ in the paired sums. At $N=8192$, the 45-digit calculation gives $\|\mathcal F_N(u_0)-u_0\|_\star<6.41\times10^{-11}$. The bounds on the two components of $\mathcal F(u_0)-\mathcal F_N(u_0)$ are $3.78\times10^{-12}$ and $4.89\times10^{-10}$, respectively. Their weighted maximum, added to the finite-sum residual, gives $\|\mathcal F(u_0)-u_0\|_\star<1.62\times10^{-10}$. With the Lipschitz constant $0.65$, this is sufficient for the ball of radius $10^{-4}$ to map into itself. The contraction mapping theorem gives a unique fixed point $u_\ast$ in that ball and the estimate
$$
\|u_\ast-u_0\|_\star
\le \frac{\|\mathcal F(u_0)-u_0\|_\star}{1-0.65}
<5\times10^{-10}.
$$
The displayed distance uses the high-precision evaluation of the finite-sum residual. The convergence and omitted-sum estimates concern the projected equations (DS-B81).

## Results and scope

<!-- CLAIMS: C-009 -->
The gap in the projected fermion poles at zero dispersion is $\phi/Z\simeq0.02316376438$. The zero bosonic frequency gives $D_0\simeq1.95390218$ and $v_0\simeq0.87941394$. At frequency $\nu_4$ the corresponding values are $D_4\simeq1.88449343$ and $v_4\simeq0.93372611$. Holding $W_m$ fixed at the values calculated from $(\phi,Z)=(0.025,1)$ gives $\phi/Z\simeq0.02316430932$ at $N=32768$. The momentum- and frequency-dependent microscopic self-energy and current vertex remain NOT COMPUTED (DS-B80, DS-B81).
