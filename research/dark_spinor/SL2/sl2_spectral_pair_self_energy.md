# The first fermion response with three spectral exchanges

## Fixed spectral input

<!-- CLAIMS: C-001 -->
Use a flat Euclidean Dirac field of mass $m>0$ and $N$ internal components. Let its free propagator be $S_0(P)=(m-i\slashed P)/(m^2+P^2)$, with $\slashed P=\sum_\mu\gamma_\mu P_\mu$ and $\{\gamma_\mu,\gamma_\nu\}=2\delta_{\mu\nu}I_4$. The Euclidean $\gamma_5$ is the product of the four gamma matrices, anticommutes with each of them and squares to one. The auxiliary amplitude and phase couple through $I_4$ and $i\gamma_5$. A unit-charge vector couples through $i\gamma_\mu$. The three respective scalar covariances per common factor $1/N$ are prescribed by the positive spectral representation after Euclidean pole subtraction. For $j=\sigma,\pi,T$, write $D_j(K^2)=\int_{[0,\infty)}d\mu_j(\nu)/(K^2+\nu)$ with positive finite measures, where $\nu$ is mass squared. The phase and vector measures contain massless atoms and the amplitude measure has only the massive continuum for the benchmark. The vector covariance has the transverse tensor $\delta_{\mu\nu}-K_\mu K_\nu/K^2$ (DS-B99n, DS-B99q, DS-B99s, DS-B99z).

<!-- CLAIMS: C-002 -->
Expand the inverse Dirac propagator to first exchange. Averaging the second-order expansion of the inverse operator and then taking its inverse gives $-M S_0(L)M$ for a boson with vertex $M$, where $L=P-K$. This has numerator $i\slashed L-m$ for the amplitude and $i\slashed L+m$ for the phase. Thus they enter the wavefunction with the same sign and the scalar mass with opposite signs. Define $A,B$ through $S^{-1}(P)=i\slashed P\,A(P^2)+B(P^2)$, with matching conditions $A(0)=1,B(0)=m$. Write $\mathcal A=N(A-1)$ and $\mathcal B=N(B/m-1)$ for the normalized first corrections (DS-B99s, DS-B99z).

## Removing the exchange cutoffs

<!-- CLAIMS: C-003 -->
Let $s=P^2$, $x$ be the boson Feynman parameter, $z=1-x$, $\Delta_\nu(s)=x\nu+zm^2+xzs$ and $L_\nu(s)=\log[\Delta_\nu(s)/\Delta_\nu(0)]$. Combining denominators shifts $K$ by $zP$ and the remaining even contribution of $i\slashed L$ is $ix\slashed P$. Subtracting the scalar and vector coefficients at $s=0$ gives (DS-B99z).

<!-- CLAIMS: C-004 -->
$$
 \mathcal A_{\sigma+\pi}(s)
 =-\frac{1}{16\pi^2}\int[d\mu_\sigma(\nu)+d\mu_\pi(\nu)]\int_0^1 xL_\nu(s)\,dx ,
 \qquad
 \mathcal B_{\sigma+\pi}(s)
 =\frac{1}{16\pi^2}\int[d\mu_\sigma(\nu)-d\mu_\pi(\nu)]\int_0^1 L_\nu(s)\,dx .
$$

<!-- CLAIMS: C-005 -->
At nonzero vector exchange the gauge contribution uses the same $L_\nu,\Delta_\nu$. Its wavefunction integrand with respect to $d\mu_T(\nu)dx/(16\pi^2)$ is $(2-3x)L_\nu-x\int_0^1 L_{\alpha\nu}d\alpha+2xz^2s\int_0^1\Delta_{\alpha\nu}^{-1}d\alpha$. Its mass integrand in the same normalization is $-3L_\nu$. Both pair contributions and the gauge contribution are from the same fixed internal mass. A common Schwinger cutoff on the shifted loop gives differences of $\int dt\, e^{-t\Delta}/t$ whose absolute values are bounded by $L_\nu(s)$. The remaining third-power integral in the vector wavefunction is bounded using $xz^2s/\Delta_{\alpha\nu}(s)\le z$. Since $0\le L_\nu(s)\le\log(1+s/m^2)$ and all three spectral masses are finite, the Schwinger cutoff and an upper spectral mass cutoff can be removed jointly in these first exchanges (DS-B99q, DS-B99s, DS-B99z).

<!-- CLAIMS: C-006 -->
Write $M_j=\int d\mu_j$ for the total spectral mass in channel $j$. At fixed finite $\nu$ and $0<x<1$, $L_\nu(s)/\log(s/m^2)$ tends to one as $s\to\infty$. Dominated convergence gives the combined logarithmic coefficients $-(M_\sigma+M_\pi)/(32\pi^2)$ for $\mathcal A$ and $(M_\sigma-M_\pi-3M_T)/(16\pi^2)$ for $\mathcal B$. The vector-exchange wavefunction coefficient at this order in the logarithm vanishes because $\int_0^1(2-4x)dx=0$ after taking the limit of its two logarithms. The rational term is bounded at all transfers. The large-transfer limit is taken after both cutoffs are removed. These statements describe the first coefficient in the exchange expansion, whose corrections can become large for sufficiently high momentum at fixed $N$ (DS-B99s, DS-B99z).

## Numerical checks

<!-- CLAIMS: C-007 -->
Use $m^2=1/4$ and the reference pre-subtraction inverse data $a=0.05$, $b=0.02$, and $c=0.01$ for amplitude curvature, phase slope, and vector slope. The three total spectral masses are approximately $69.39929248$, $103.65838704$, and $172.89109318$. They give combined logarithmic coefficients $-0.54795028$ and $-3.50148516$. At $s=4$ the amplitude and phase contribute approximately $(\mathcal A,\mathcal B)=(-0.03448527,0.08490454)$ and $(-0.39322711,-0.67626357)$. Adding the vector exchange gives $(-0.33527171,-4.59955311)$. Rust computes the three channels with two quadrature orders. Wolfram independently evaluates the two pair contributions and the three total masses; the vector exchange has an independent replay in the previous common-mass calculation (DS-B99q, DS-B99s, DS-B99z).

<!-- CLAIMS: C-008 -->
![Mass corrections from the amplitude, phase, and vector exchanges, added at the level of the inverse (DS-B99z).](sl2_spectral_pair_self_energy_figure.pdf)

<!-- CLAIMS: C-009 -->
This is the first common inverse correction with all three prescribed positive spectra, matched at zero momentum. The calculation holds the covariances fixed while determining the fermion inverse. An action producing the spectra and the full coupled change of the gap, response and off-shell vertex remain undetermined (DS-B99q, DS-B99x, DS-B99z).
