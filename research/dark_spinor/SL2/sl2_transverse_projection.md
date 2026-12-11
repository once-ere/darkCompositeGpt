# SL2 two-patch gap with the Matsubara cutoff removed

## Specified projection

<!-- CLAIMS: C-001 -->
Work on a fixed flat coframe in SL2.2 with a balanced mixed-species gap and two momentum patches for a transverse current loop. The anomalous amplitude $\phi$ and the normal frequency factor $Z$ are constant in this projection. The shifted current patches have dispersions $\pm\xi_Q$, and the gap projection uses dispersion zero. Use $T=0.006$, $q=0.8$, $\xi_Q=0.18$, and $\lambda_T=0.0015$ in dimensionless model units. Define $\omega_n=(2n+1)\pi T$, $\nu_m=2\pi mT$, $\tau_i$ as Pauli matrices in Nambu space, and $G_\pm^{-1}(i\omega_n)=i\omega_n ZI-\phi\tau_1\mp\xi_Q\tau_3$. The current insertion in this projection is the Nambu identity. These are prescribed low-energy amplitudes and a fixed transfer (DS-B80).

<!-- CLAIMS: C-002 -->
The two eigenvalues of each paired Hamiltonian are $\pm Z E$ with $E=\sqrt{\phi^2+\xi_Q^2}/Z$. The two patch directions have dot product $\chi=(\phi^2-\xi_Q^2)/(\phi^2+\xi_Q^2)$. For pole signs $s,t=\pm1$ the trace of the two projectors is $(1+st\chi)/2$. Summing the current ring using the Fermi occupation gives
$$
K_m=K_d+\frac{c_\Pi}{Z^2}\left[
-\frac{(1-\chi)2E\tanh[E/(2T)]}{\nu_m^2+4E^2}
-\mathbf 1_{m=0}\frac{(1+\chi)\operatorname{sech}^2[E/(2T)]}{4T}
\right].
$$
The inputs are $K_d=0.25$ and $c_\Pi=0.01$. The static equal-energy terms are the derivative of the Fermi occupation. The opposite-energy terms enter at every transfer. This ring is evaluated without a frequency cutoff (DS-B80).

<!-- CLAIMS: C-003 -->
For the transverse Maxwell variable $A_T$ and auxiliary variable $b_T$ use a Gaussian inverse block with diagonal entries $M_m+K_m$ and $K_m+1/f_m$ and off-diagonal entries $K_m$. Take $M_m=(q^2+\nu_m^2/c_\gamma^2)/(4\pi e_d^2)$ with $c_\gamma=4$, $e_d^2=0.15$, and $f_m=0.7/[1+(\nu_m/0.15)^2]$. Fermions see $A_T+b_T$. The block gives the current covariance $W_m$, Maxwell response $D_m$, and induced transverse vertex coefficient $v_m$ (DS-B80).
$$
W_m=\frac{1}{(M_m^{-1}+f_m)^{-1}+K_m},\qquad
v_m=\frac{1}{1+f_mK_m},\qquad
D_m=\frac{1}{M_m+v_mK_m}.
$$

## Infinite sums and fixed-point bound

<!-- CLAIMS: C-004 -->
Write $F_n=\phi/[(Z\omega_n)^2+\phi^2]$ and $H_n=Z\omega_n/[(Z\omega_n)^2+\phi^2]$. Match the zero-exchange gap to $\phi_{\rm cal}=0.025$ by $g_0=2\phi_{\rm cal}/\tanh[\phi_{\rm cal}/(2T)]$. Project the dressed gap and normal equations at external $\omega_0$, pairing terms at $n$ with terms at $-n-1$. The fixed-point map is (DS-B80)
$$
\begin{aligned}
\phi'&=\frac{g_0}{2Z}\tanh\!\left(\frac{\phi}{2TZ}\right)
    -\lambda_T T\sum_{n=0}^\infty (W_n+W_{n+1})F_n,\\
Z'&=1+\frac{\lambda_T}{\pi}\sum_{n=0}^\infty (W_n-W_{n+1})H_n .
\end{aligned}
$$

<!-- CLAIMS: C-005 -->
On $\phi\in[0.023,0.024]$ and $Z\in[1,1.01]$ one has $0.178<E<0.183$, $K_m>0.193$, and $W_m$ decreasing in $m\ge0$. Both $M_m^{-1}$ and $f_m$ decrease, and $K_m$ increases as the negative ring terms decay. Set $b=2\pi T$ and $C_W=(4\pi e_d^2 c_\gamma^2+0.7(0.15)^2)/b^2$. For $m\ge1$, $W_m\le C_W/m^2$. For the omitted pair indices $n\ge N>1$ the anomalous sum is bounded, with its prefactor, by $2\lambda_T T C_W\phi/[3b^2 Z^2(N-1)^3]$. In the normal sum, telescoping the positive differences bounds the omission by $\lambda_T C_W/(\pi b Z N^3)$. These bounds are uniform on the indicated rectangle (DS-B80, DS-B81).

<!-- CLAIMS: C-006 -->
Let $u_0=(0.02320073178666,1.00159591540854)$. The weighted norm is $\|(x,y)\|_\star=\max(|x|,|y|/5)$. On the rectangle above, $W_0<2.2$. With $a_0=0.126$, the derivatives of the ring obey
$$
|\partial_\phi K_m|\le\frac{0.017}{\nu_m^2+a_0},
\qquad
|\partial_Z K_m|\le\frac{0.023}{\nu_m^2+a_0}.
$$
For these bounds use $|1-\chi|\le2$, $|\partial_\phi\chi|<3$, $|\partial_\phi E|<0.134$, $|\partial_Z E|<0.183$, and $\operatorname{sech}^2(E/(2T))<10^{-12}$. In differentiating the opposite-energy term, the derivative with respect to $E$ of $2E/(\nu_m^2+4E^2)$ is bounded in absolute value by $2/(\nu_m^2+4E^2)$. The occupation derivative makes the bound $2.001/(\nu_m^2+a_0)$ sufficient. The static term and its derivatives fit inside the displayed margins (DS-B81).

<!-- CLAIMS: C-007 -->
To differentiate the normal sum use $\partial W_m=-W_m^2\partial K_m$ and $\sum_{m\ge0}(\nu_m^2+a_0)^{-1}\le a_0^{-1}+\pi/(2b\sqrt{a_0})<125.32$. Thus the total absolute variation of $\partial W_m$ is at most twice its absolute sum. Also $|H_n|<22$, $|\partial_\phi H_n|<1250$, and $|\partial_Z H_n|<22$. The gap derivatives use $T\sum_{n\in\mathbb Z} F_n\le1/2$, $|\partial_\phi F_n|\le F_n/\phi$, and $|\partial_Z F_n|\le2F_n/Z$. Including the explicit instantaneous term gives weighted Jacobian row bounds below $0.428$ and $0.623$. The map is a contraction with constant $0.65$ on the closed weighted ball of radius $10^{-4}$ about $u_0$ (DS-B81).

<!-- CLAIMS: C-008 -->
At $N=8192$ the independently evaluated centered weighted finite-map defect is below $6.41\times10^{-11}$. The two component tail bounds at the center are below $3.78\times10^{-12}$ and $4.89\times10^{-10}$. Together they bound the infinite defect by $1.62\times10^{-10}$ in the weighted norm. This and the derivative bound ensure that the ball maps into itself. The contraction theorem therefore gives a unique fixed point in that ball and a distance to $u_0$ of less than $5\times10^{-10}$ in the specified norm. This proves cutoff removal for these projected equations (DS-B81).

## Results and scope

<!-- CLAIMS: C-009 -->
At the displayed fixed point the lowest-frequency gap ratio is $\phi/Z\simeq0.02316376438$, the static photon response is $D_0\simeq1.95390218$, and the static vertex is $v_0\simeq0.87941394$. At boson index $m=4$ the dynamical response gives $D_4\simeq1.88449343$ and $v_4\simeq0.93372611$. Freezing the exchange at $(\phi,Z)=(0.025,1)$ gives gap ratio $0.02316430932$ on the $N=32768$ grid. The calculation evolves two projected fermion amplitudes and a transfer-dependent transverse block. The unprojected continuum momentum and frequency profiles and the gauge-conserving microscopic vertex are NOT COMPUTED (DS-B80, DS-B81).
