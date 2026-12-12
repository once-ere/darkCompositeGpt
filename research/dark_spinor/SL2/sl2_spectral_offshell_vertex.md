# First off-shell vertex with a positive transverse spectral input

## Definition of the exchange and its subtraction

<!-- CLAIMS: C-001 -->
Use four real Euclidean momentum coordinates, Hermitian Dirac matrices $\gamma_\alpha$ with $\{\gamma_\alpha,\gamma_\beta\}=2\delta_{\alpha\beta}I_4$, and $\slashed P=\sum_\alpha \gamma_\alpha P_\alpha$. Use the free internal inverse $S_0(P)^{-1}=m+i\slashed P$, with $m>0$. The loop covariance is $P_T^+(K^2)T_{\alpha\beta}(K)/N$, where $N$ is the number of Dirac components and $T_{\alpha\beta}(K)=\delta_{\alpha\beta}-K_\alpha K_\beta/K^2$. The scalar factor is prescribed as $P_T^+(s)=\int d\mu(\nu)/(s+\nu)$. Here the positive measure in mass squared $\nu$ has an atom $1/c$ at zero, with $c>0$ the transverse inverse slope, and a continuous part above $4m^2$. Its total mass is finite and equals $-r_T$, the negative of the removed Euclidean pole residue (DS-B99q, DS-B99t).

<!-- CLAIMS: C-002 -->
For incoming and outgoing momenta $P,P'$ set $Q=P'-P$. The first correction to the unit-charge vertex $i\gamma_\mu$ is $\mathcal V_\mu/N$. Define $\mathcal V_\mu$ by subtracting the zero-momentum integrand. The sign follows from varying the inverse correction $\gamma_\alpha S_0\gamma_\beta$ with respect to the external potential, using $\delta S_0=-S_0\,\delta(S_0^{-1})S_0$ (DS-B99s, DS-B99t).

<!-- CLAIMS: C-003 -->
$$
 \mathcal V_\mu(P',P)=-\int_{\mathbb R^4}\frac{d^4K}{(2\pi)^4}\,
 P_T^+(K^2)T_{\alpha\beta}(K)
 \gamma_\alpha
 [S_0(P'-K)i\gamma_\mu S_0(P-K)-S_0(-K)i\gamma_\mu S_0(-K)]
 \gamma_\beta .
$$

<!-- CLAIMS: C-004 -->
This integral gives the matrix correction for arbitrary finite Euclidean $P,P'$. For momenta in a bounded set, the product difference inside brackets is bounded by a constant times $|K|^{-3}$ at large $|K|$, since each free propagator is $O(|K|^{-1})$ and its first derivative is $O(|K|^{-2})$. Near zero the massive fermion propagators are bounded. The positive spectral representation bounds $P_T^+(K^2)$ by $(-r_T)/K^2$ on the entire integration domain except $K=0$. The absolute integral of the subtracted expression is finite. The same bound applies if the spectral measure is truncated and if the integrand is multiplied by a uniformly bounded ultraviolet cutoff tending pointwise to one. Thus both cutoffs can be removed on any joint path in this exchange (DS-B99q, DS-B99t).

<!-- CLAIMS: C-005 -->
The identity $S_0(P'-K)i\slashed Q S_0(P-K)=S_0(P-K)-S_0(P'-K)$ establishes the Ward contraction before the loop integral. The subtraction of the zero-momentum vertex is the subtraction of $Q_\mu\partial_{P_\mu}\Sigma(0)$ in that contraction, since $\partial_{P_\mu}S_0=-S_0i\gamma_\mu S_0$. Here $Sigma$ denotes the first inverse correction multiplied by $N$. Take the derivative as the Taylor coefficient of the integrand at fixed loop momentum, before its loop integration. Its finite version $\Sigma_R$ is the loop with the propagator Taylor remainder $S_0(P-K)-S_0(-K)-P_\mu\partial_{P_\mu}S_0(-K)$, with the same covariance and Dirac factors as the exchange. This remainder has the same integrable power bound. Hence $Q_\mu\mathcal V_\mu=\Sigma_R(P')-\Sigma_R(P)$ without moving a divergent integral (DS-B99s, DS-B99t).

## An off-shell transverse projection

<!-- CLAIMS: C-006 -->
Evaluate $P'=p e_4,\ P=-p e_4$, with Euclidean basis vectors $e_\mu$ and $p>0$. Write $s=p^2$ and note that the transfer squared is $4s$. Define $v_\mu=-i\,\operatorname{tr}(\gamma_\mu\mathcal V_\mu)/4$ with no index sum. The Ward identity determines $v_4$: if the vector part of $\Sigma_R(P)$ is $i\slashed P\,\mathcal A(s)$, then $v_4=\mathcal A(s)$. A vertex built only from the endpoint inverse functions has correction $i\gamma_\mu\mathcal A(s)$ at these momenta, since $P'+P=0$. The difference $v_1-v_4$ is therefore the Dirac trace of the transverse remainder relative to that vertex (DS-B99s, DS-B99t).

<!-- CLAIMS: C-007 -->
To compute the trace, put $A=P'-K$, $B=P-K$, and $H=e_\mu+2K_\mu K/K^2$. Moving the outer gamma matrices around the trace gives $T_{\alpha\beta}\gamma_\beta\gamma_\mu\gamma_\alpha=-\slashed H$. The projected numerator is $(m^2+A\cdot B)H_\mu-(H\cdot A)B_\mu-(H\cdot B)A_\mu$. Put $k=|K|$ and $t=K_4/k$. For the direction $\mu=1$ average $K_1^2/k^2$ over the spatial sphere at fixed $t$, giving $a=(1-t^2)/3$. For $\mu=4$ use $a=t^2$. Before the zero-momentum subtraction the denominators are $(m^2+k^2+s)^2-4k^2 s t^2$. The numerators are $(m^2+k^2-s)(1+2a)-6k^2a$ for $\mu=1$ and $(m^2+k^2+s)(1+2a)-6k^2a$ for $\mu=4$. The radial-angular measure after the spatial average is $k^3\,dk\,\sqrt{1-t^2}\,dt/(4\pi^3)$ on $-1\le t\le1$ (DS-B99t).

<!-- CLAIMS: C-008 -->
With $m^2=1/4$ and $c=0.01$, at $s=1,4,16$ the transverse trace differences $v_1-v_4$ are approximately $-1.65539531$, $-2.13934905$, and $-2.45262640$. The parallel traces agree with the matched first-exchange vector coefficients $0.03618937$, $0.09244068$, and $0.17898132$. Rust integrates the positive spectral representation with radial and angular Gaussian quadrature. Wolfram contracts explicit Clifford matrices in exact arithmetic at a test momentum and computes the covariance directly by subtracting its Euclidean pole, then uses adaptive quadrature in the original loop radius (DS-B99q, DS-B99s, DS-B99t).

<!-- CLAIMS: C-009 -->
![Off-shell Dirac traces and the additional transverse projection in symmetric kinematics (DS-B99t).](sl2_spectral_offshell_vertex_figure.pdf)

<!-- CLAIMS: C-010 -->
The matrix integral and the numerical transverse trace use the first exchange with the prescribed covariance and fixed mass. Both internal responses are held fixed. The full self-consistent microscopic vertex, polarization and gap still depend on the dynamics that generate the covariance and on higher exchange kernels (DS-B99q, DS-B99s, DS-B99t).
