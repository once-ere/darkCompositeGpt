# Finite screening corrections from the spatial gap vertices

## A matched comparison of two Euclidean gaps

<!-- CLAIMS: C-001 -->
Let $P=(p_0,\mathbf p)$ be the Euclidean loop frequency and spatial momentum in flat spacetime. The particle–hole block combines a particle and an opposite-species hole carrying the same Abelian charge, normalized to one. Its inverse propagator is $M_\Delta(P)=ip_0 I_2-\xi(\mathbf p)\tau_3-\Delta(P)\tau_1$, with $\xi=(|\mathbf p|^2-k_F^2)/(2m)$, $m=3$, $k_F=2$, and $\tau_1,\tau_3$ the two Pauli matrices with off-diagonal ones and diagonal entries $(1,-1)$, respectively. Put $G_\Delta=M_\Delta^{-1}$. Compare a gap $\Delta(P)=0.03+0.04\,e^{-|P|^2}$ to the constant reference gap $0.03$, where $|P|^2=p_0^2+|\mathbf p|^2$ in model units (DS-B99c, DS-B99e).

<!-- CLAIMS: C-002 -->
The gap kernel is made gauge covariant by a straight Wilson segment, the phase factor of the gauge potential integrated between the two points of the kernel. Its derivatives supply a one-gauge-field vertex and a two-gauge-field contact. With external momentum $Q$ and repeated Euclidean indices summed, write these as

<!-- CLAIMS: C-003 -->
$$
 \begin{aligned}
 \Gamma_\mu(P;Q)&=\int_{-1/2}^{1/2}\partial_\mu M_\Delta(P+tQ)\,dt,\\
 \Gamma_{\mu\nu}(P;Q,-Q)&=\int_{-1}^{1}(1-|t|)\,\partial_\mu\partial_\nu M_\Delta(P+tQ)\,dt.
 \end{aligned}
$$

<!-- CLAIMS: C-004 -->
Here the derivatives are with respect to momentum components. The weight $1-|t|$ is the distribution of the difference of the two parameters on the segment. With $G_\pm=G_\Delta(P\pm Q/2)$, the polarization integrand is

<!-- CLAIMS: C-005 -->
$$
 \operatorname{tr}\bigl[G_+\Gamma_\mu(P;Q)G_-\Gamma_\nu(P;-Q)
 -G_\Delta(P)\Gamma_{\mu\nu}(P;Q,-Q)\bigr].
$$

<!-- CLAIMS: C-006 -->
The trace is over the two particle–hole entries. Take the difference between the given gap and its constant reference before integrating over $d^4P/(2\pi)^4$. Denote the result by $\delta\Pi_{\mu\nu}(Q)$. The difference is absolutely integrable because every difference of vertices or propagators contains Gaussian decay, and both propagators have an everywhere positive gap in their denominators. The matched Ward identities make $Q^\mu\delta\Pi_{\mu\nu}=0$. Here the Ward identity is the relation between a contracted gauge vertex and the change of the inverse propagator at its endpoints. In the integrated polarization it cancels the contracted product of two vertices against the contracted contact term (DS-B99c, DS-B99e).

## Full-line quadrature and a diagnostic comparison

<!-- CLAIMS: C-007 -->
Take $Q=(\eta,q,0,0)$, where $\eta$ is the external Euclidean frequency and $q$ the magnitude of the spatial transfer. Let $r=|\mathbf p|\ge0$ and $x=p_1/r\in[-1,1]$, with $p_0\in\mathbb R$. For components $00$, $01$, $11$ and $22$, the trace depends on the azimuthal angle in the perpendicular plane only through $p_2^2$, in terms proportional to at most one power of this square. The exact angular average replaces it by $r^2(1-x^2)/2$. The remaining measure is $dp_0\,r^2\,dr\,dx/(8\pi^3)$. Integrate the frequency and radial variables by Gaussian quadrature on finite intervals and rationally mapped infinite tails. The analytic Gaussian bound controls the discarded-cutoff limit, and the mapped intervals cover the full domains (DS-B99e).

<!-- CLAIMS: C-008 -->
For comparison form a **kinetic-only insertion** by retaining the Gaussian gap in both propagators while using only the vertices and contact of the constant-gap inverse propagator. It drops the derivatives of the momentum-dependent gap. The trace is symmetric in its probe labels here: transposing the product of symmetric two-by-two matrices and cycling the trace exchanges the two insertions. Define the numerical Ward residual as the larger of $|\eta\delta\Pi_{00}+q\delta\Pi_{01}|$ and $|\eta\delta\Pi_{01}+q\delta\Pi_{11}|$. The transverse component reported here is $\delta\Pi_{22}$, with probe direction perpendicular to the spatial transfer. The kinetic-only calculation is a diagnostic of the omitted vertices (DS-B99c, DS-B99e).

<!-- CLAIMS: C-009 -->
At $(\eta,q)=(0.08,0.45)$, the complete gauge insertion gives $\delta\Pi_{00}\simeq-2.91639\times10^{-3}$ and $\delta\Pi_{22}\simeq-4.11586\times10^{-4}$. The kinetic-only result for the transverse difference is about $-5.07398\times10^{-4}$. On the finest quadrature its Ward residual is about $4.81\times10^{-5}$, compared with about $2.91\times10^{-13}$ for the complete insertion. Across all four tested transfers the largest complete residual is about $1.28\times10^{-10}$. Wolfram independently checks the matrix trace and azimuthal average, and the four integrated resolutions are computed in Rust. The reported numbers are changes relative to the matched constant-gap reference, with common charge factors removed. The microscopic interaction and a self-consistent polarization for the solved gap remain to be derived (DS-B99e).

<!-- CLAIMS: C-010 -->
![Full versus kinetic-only transverse response changes and Ward residuals for fixed frequency.](sl2_completed_loop_figure.pdf)
