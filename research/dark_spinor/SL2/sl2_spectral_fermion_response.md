# Subtracted fermion self-energy from transverse spectral exchange

## Projection and subtraction

<!-- CLAIMS: C-001 -->
Use the flat projected Dirac saddle with fixed internal mass $m>0$, $N$ components and unit Abelian charge. The four Euclidean Dirac matrices satisfy $\{\gamma_\mu,\gamma_\nu\}=2\delta_{\mu\nu}I_4$. Write $\slashed P=\sum_\mu\gamma_\mu P_\mu$, $s=P^2$, and $S_0(P)=(m-i\slashed P)/(P^2+m^2)$. Use the transverse covariance $(\delta_{\mu\nu}-K_\mu K_\nu/K^2)P_T^+(K^2)/N$, with $P_T^+(K^2)=\int d\mu(\nu)/(K^2+\nu)$ as prescribed by DS-B99q. The positive measure in mass squared $\nu$ has a massless atom of weight $1/c$, a cut above $4m^2$, and total mass $-r_T>0$. Here $c$ is the matched vector slope and $r_T$ the residue of the removed positive Euclidean pole (DS-B99q, DS-B99s).

<!-- CLAIMS: C-002 -->
Define $S^{-1}(P)=i\slashed P A(s)+B(s)$ to first order in the exchange, matched by subtraction at $A(0)=1,B(0)=m$. The normalized corrections are $\mathcal A=N(A-1)$ and $\mathcal B=N(B/m-1)$. Expanding the Euclidean inverse of $S_0^{-1}+i\gamma_\mu A_\mu^{\mathrm{gauge}}$ to second order and then inverting its gauge average gives the inverse correction with numerator $\gamma_\mu(m-i\slashed L)\gamma_\nu(\delta_{\mu\nu}-K_\mu K_\nu/K^2)$, where $L=P-K$. It reduces to scalar numerator $3m$ and vector numerator $i[\slashed P-3\slashed K+2(K\cdot P)\slashed K/K^2]$ by the Clifford relations (DS-B99s).

<!-- CLAIMS: C-003 -->
For the first two vector terms combine denominators with $x$ the photon parameter and shift $K$ by $(1-x)P$. For the last term use $1/[K^2(K^2+\nu)]=\int_0^1 d\alpha/(K^2+\alpha\nu)^2$. Feynman combination of the squared photon denominator has weight $2x$. After shifting, the angular average of $(K\cdot P)K$ projected onto $P$ is $\ell^2/4+(1-x)^2s$, where $\ell$ is the shifted loop momentum (DS-B99s).

## Joint removal of the two integral cutoffs

<!-- CLAIMS: C-004 -->
Put $z=1-x$, $\Delta_\nu(s)=x\nu+zm^2+xzs$ and $L_\nu(s)=\log[\Delta_\nu(s)/\Delta_\nu(0)]$. A bar averages over $\alpha$ from zero to one. Use a common Schwinger cutoff $\lambda>0$ after combining denominators and shifting the Gaussian loop. With combined squared mass $\Delta$, the second-power integral is $(16\pi^2)^{-1}\int_\lambda^\infty e^{-t\Delta}dt/t$. The third-power integral is $e^{-\lambda\Delta}/(32\pi^2\Delta)$. Its loop moment with inserted $\ell^2$ equals the second-power Schwinger integral. After subtraction the magnitude of the second-power difference is bounded by $L_\nu(s)/(16\pi^2)$. The numerator of the third-power term obeys $xz^2s/\Delta_{\alpha\nu}(s)\le z$. Since $L_\nu(s)\le\log(1+s/m^2)$ and the spectral mass is finite, dominated convergence removes the Schwinger and upper spectral mass cutoffs jointly (DS-B99q, DS-B99s).

<!-- CLAIMS: C-005 -->
$$
\begin{aligned}
 \mathcal A(s)&=\frac{1}{16\pi^2}\int d\mu(\nu)\int_0^1 dx\,
 \left[(2-3x)L_\nu(s)-x\,\overline{L_{\alpha\nu}(s)}
        +2xz^2s\,\overline{\Delta_{\alpha\nu}(s)^{-1}}\right],\\
 \mathcal B(s)&=-\frac{3}{16\pi^2}\int d\mu(\nu)\int_0^1 L_\nu(s)\,dx .
\end{aligned}
$$

<!-- CLAIMS: C-006 -->
At $\nu=0$, the vector integrand is the derivative of $2xz\log(1+xs/m^2)$ with respect to $x$. Hence the massless atom contributes zero to $\mathcal A(s)$ for every $s$. It contributes $-3[(1+m^2/s)\log(1+s/m^2)-1]/(16\pi^2c)$ to $\mathcal B(s)$ for $s>0$. The total scalar correction is negative and strictly decreasing there. Since $L_\nu(s)/\log(s/m^2)\to 1$ for fixed $0<x<1$ and finite $\nu$, with a uniform bound at large $s$, $\mathcal B(s)/\log(s/m^2)\to -3(-r_T)/(16\pi^2)$ (DS-B99q, DS-B99s).

## Ward contraction from the subtracted inverse

<!-- CLAIMS: C-007 -->
Let $Q=P'-P$ and $s'={P'}^2$. Define $\delta A=[A(s')-A(s)]/(s'-s)$ and $\delta B=[B(s')-B(s)]/(s'-s)$ with the derivative at coincidence. The parameter integrands and their first transfer derivatives have integrable bounds on bounded transfer intervals. A Ward-compatible vertex for this inverse is (DS-B86, DS-B99s).

<!-- CLAIMS: C-008 -->
$$
 \Gamma_\mu(P',P)=\frac{i}{2}[A(s')+A(s)]\gamma_\mu+
 (P'+P)_\mu\left[\frac{i}{2}(\slashed P'+\slashed P)\delta A+\delta B\right].
$$

<!-- CLAIMS: C-009 -->
Contracting with $Q_\mu$ uses $Q\cdot(P'+P)=s'-s$ and gives $S^{-1}(P')-S^{-1}(P)$. This identity fixes a contraction. An extra transverse vertex has zero contraction with $Q$ and needs its own equation (DS-B86, DS-B99s).

## Replay and scope

<!-- CLAIMS: C-010 -->
With $m^2=1/4$ and $c=0.01$, at $s=1,4,16$ the vector corrections are $0.03618937$, $0.09244068$, and $0.17898132$, and the scalar corrections are $-1.97791240$, $-4.00819408$, and $-6.67763910$. Rust compares two quadrature orders and evaluates the Ward identity at noncollinear real momenta. Wolfram checks the analytic mass average against separate quadrature, and tests the identity symbolically. Its numerical mass integral stops at logarithmic mass $40$. After integrating over $x$ the kernels are bounded at large $\nu$ by a constant times $s[1+\log(1+\nu/m^2)]/\nu$, obtained using $\log(1+y)\le y$ before averaging over $\alpha$. With finite spectral mass the resulting tail is negligible at the precision displayed (DS-B99q, DS-B99s).

<!-- CLAIMS: C-011 -->
![First vector and mass corrections around the fixed flat saddle (DS-B99s).](sl2_spectral_fermion_response_figure.pdf)

<!-- CLAIMS: C-012 -->
This gives both momentum-dependent functions in the first transverse exchange and a vertex satisfying the Ward identity for that inverse. The input covariance and internal mass are fixed. Self-consistent feedback into the propagators and the full off-shell transverse vertex remain unresolved (DS-B99q, DS-B99r, DS-B99s).
