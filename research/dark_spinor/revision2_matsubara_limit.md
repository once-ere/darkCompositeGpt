# Matsubara cutoff dependence of the exchange equations

<!-- CLAIMS: C-001 -->
Assume a cubic lattice of side $L=4$ with periodic spatial boundary conditions and $\mathcal V=L^3=64$ momenta, and measure energies in the free band half-width. At temperature $T=0.045$ use band energy $\xi_k=-\sum_{j=1}^3\cos k_j/3-0.12$ at spatial momenta $k_j=2\pi j_k/L$ with $j_k\in\{0,1,2,3\}$. Let $v(q)=4.2/(1+\widehat q^2)$, $D_0(q)=0.15/(0.25+\widehat q^2)$, and $\widehat q^2=4\sum_j\sin^2(q_j/2)$. This is a massive scalar exchange and a prescribed massive Abelian density-channel interaction. The matter variable $G(k,n)$ is a two-by-two Nambu Green matrix and the internal scalar bubble uses the trace of two $G$ matrices. Here $n,m$ denote integer fermion and boson frequency indices, with $\omega_n=(2n+1)\pi T$ and $\nu_m=2m\pi T$. The approximation is exchange with the partially dressed ring. The following equations define the particular self-consistent problem (DS-B63).

<!-- CLAIMS: C-002 -->
The Matsubara sum of the instantaneous self-energy has a symmetric fermionic prescription. Split $\Sigma(k,n)=S_k+Y(k,n)$ and $D(q,m)=D_0(q)+\delta D(q,m)$ with
$$
\begin{aligned}
G(k,n)^{-1}&=i\omega_n-\xi_k\tau_3-S_k-Y(k,n),\\
S_k&=-\mathcal V^{-1}\sum_q[v(q)+D_0(q)]\,\rho_{k-q},\qquad \rho_k=T\sum_n G(k,n),\\
Y(k,n)&=-T\mathcal V^{-1}\sum_{q,m}\delta D(q,m)G(k-q,n-m),\\
\Pi(q,m)&=-T\mathcal V^{-1}\sum_{k,n}\operatorname{tr}[G(k+q,n+m)G(k,n)],\\
D(q,m)&=\big[D_0(q)^{-1}+\Pi(q,m)\big]^{-1}.
\end{aligned}
$$
Here $\tau_3=\operatorname{diag}(1,-1)$ is the Nambu charge matrix. The approximation retains the effect of $D$ on the anomalous self-energy and returns the new $G$ to the ring (DS-B63).

<!-- CLAIMS: C-003 -->
For fermion half-window $N$, set $Y(k,n)=0$ outside $-N\leq n<N$ and retain $|m|\leq N$ in the dynamic exchange. Define the reference Hamiltonian $H_k=\xi_k\tau_3+S_k$, which is Hermitian and traceless on the paired ansatz and has eigenvalues $\pm E_k$, and $G_H(k,n)=(i\omega_n-H_k)^{-1}$. Add the difference of the computed and reference propagators to $\rho_H(k)=-H_k\tanh(E_k/(2T))/(2E_k)$, its exact symmetric equal-time sum. For the ring subtract the product of two $G_H$ matrices and restore their complete sum. For energies $a,b$ of $H_k,H_{k+q}$, the restored sum uses projector overlap times $(f(a)-f(b))(b-a)/((b-a)^2+\nu_m^2)$, where $f(a)=1/(e^{a/T}+1)$ and the coincident static quotient is $-f'(a)$. The paired signs give the real reference kernel and the computed difference is checked for reality. Each difference is summed wherever either shifted propagator differs from its reference. Integer frequencies never wrap. The finite-volume paired solution is evaluated at $N=4,8,16,24,32$ (DS-B63).

<!-- CLAIMS: C-004 -->
At $N=32$ the lowest-frequency anomalous self-energy at the representative near-Fermi-level mode $k=(3\pi/2,3\pi/2,3\pi/2)$ and $n=0$ is $0.1965648953$. The zero-transfer ring is $0.0563279221$ and the screened interaction is $0.5803848756$. At spatial transfer $(0,0,2\pi/L)$ and boson index $m=1$, the ring is $0.4523751722$. Increasing $N$ from 24 to 32 changes the anomalous self-energy by $8.0\times10^{-8}$ and the two displayed rings by less than $1.5\times10^{-7}$. The maximum matrix-entry fixed-point residual is below $10^{-13}$ at the stated windows. These differences measure cutoff sensitivity over the sampled interval. An infinite-frequency existence result and an error bound for the omitted dynamic tail are **NOT COMPUTED** (DS-B63).

<!-- CLAIMS: C-005 -->
For the static amplitude response, insert $h\tau_1$ in $H_k$, where $\tau_1$ is the Nambu matrix with off-diagonal entries one and diagonal entries zero, and repeat the self-consistent solve at $\pm h$. At $N=32$ and $h=10^{-4}$ the centered finite-difference estimate of the derivative of the full anomalous term at the same mode $h+\Sigma_{12}$ is $2.487421$, with accompanying zero-transfer $\partial_hD=0.828084$. At $N=24$, halving $h$ changes each derivative by less than $4.0\times10^{-6}$. This probe includes the changes of screening, the analytic reference and the full exchange self-energy in the specified model (DS-B63).

<!-- CLAIMS: C-006 -->
For a pure temporal gauge probe of one boson quantum, let $X[A](n)=i(\tau_3 A(n)-A(n+1)\tau_3)$ for any diagonal-in-frequency matrix $A$. The ring insertion identity is
$$
\operatorname{tr}\bigl[X[B]A+B'X[A]\bigr]
  =i\operatorname{tr}\bigl[\tau_3BA-\tau_3B'A'\bigr],
$$
where primes denote the shifted frequency and $B$ is the second line of the ring. Its sum telescopes for the reference and for the summably supported interacting difference. The screened field consequently has zero pure-gauge variation. Rust evaluates the difference insertion to under $7.0\times10^{-17}$ at the five reported windows, and the induced self-energy agrees with the charge rotation to under $2.0\times10^{-13}$ where both $n$ and $n+1$ are interior positive-frequency indices retained by the calculation. The numerical test concerns this shifted insertion identity and the constructed reference extension. Responses at the hard fermion-window boundary are **NOT COMPUTED**. Independent exact Wolfram matrix algebra checks the trace cancellation and the corresponding Dyson identity (DS-B64).

<!-- CLAIMS: C-007 -->
The full transverse gauge vertex, the spatial continuum of this exchange model, and the cutoff-independent microscopic dark-sector vertex are **NOT COMPUTED**.
