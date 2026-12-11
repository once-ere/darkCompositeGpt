# Self-consistent SL2.2 scalar gap with continuous screened transfers

## Matter projection and covariance

<!-- CLAIMS: C-001 -->
Use equal masses $m_f=3$, common Fermi momentum $k_F=2$, opposite residual charges of magnitude $g_d=0.4$, and zero temperature in a fixed flat background. The Fermi velocity is $v_F=k_F/m_f$ and the normal density of states of one component is $D=m_fk_F/(2\pi^2)$. Define the density scale $\chi_N=2g_d^2D$ and diamagnetic scale $K_{\rm dia}=\chi_N v_F^2/3$. The gap is a real constant $\Delta>0$ in this projected equation. The pairing shell has width $\Omega=0.1$ on each side in energy $\xi$ and a constant density of states. Its momentum magnitude is $p=\sqrt{k_F^2+2m_f\xi}$. Evaluate the gap equation at external momentum magnitude $k_F$ and zero Euclidean frequency. The internal Euclidean frequency $\nu$ ranges over the entire real line (DS-B93, DS-B94, DS-B95).

<!-- CLAIMS: C-002 -->
At each transfer of magnitude $q$ and absolute frequency $|\nu|$, take $w=v_Fq/(2\Delta)$, $\alpha=\nu/(2\Delta)$, and $H(s)=\int_0^1(1-y^2)/[1+s(1-y^2)]\,dy$ for $s\ge0$. In the linearized neutral paired block the screened exchange uses
$$
 \chi=\chi_N\int_0^1w^2x^2 H(\alpha^2+w^2x^2)\,dx,\qquad
 K=\frac32K_{\rm dia}\int_0^1(1-x^2)\alpha^2 H(\alpha^2+w^2x^2)\,dx.
$$
Here $x$ is the positive polar cosine on half of the Fermi surface and $y$ is the parameter of the closed loop integral. The quadratic transverse sector contains a Maxwell amplitude with inverse covariance $q^2+\nu^2$ and an auxiliary amplitude of covariance $f(\nu)=0.7/[1+(\nu/0.15)^2]$. Both couple through their sum. The auxiliary Gaussian calculation gives
$$
 Z_T=\frac1{1+fK},\quad D_T=\frac1{q^2+\nu^2+Z_TK},\quad
 W_T=\frac1{[(q^2+\nu^2)^{-1}+f]^{-1}+K},\quad
 D_{00}=\frac1{q^2+\chi}.
$$
$Z_T$ is the conditional multiplier of the transverse current vertex, $D_T$ the Maxwell covariance, $W_T$ the covariance of the total transverse field, and $D_{00}$ the screened density exchange. The kernel uses $W_T$ including its vertex contribution (DS-B93, DS-B94, DS-B95).

## Scalar equation with no auxiliary transfer cutoff

<!-- CLAIMS: C-003 -->
For each $\xi\ne0$ in the shell, define the attractive projected interaction
$$
 V_\Delta(\xi,\nu)=\frac{g_d^2D}{4k_Fp}\int_{(k_F-p)^2}^{(k_F+p)^2}
 \left[D_{00}+\frac12v_F^2W_T\right]ds,\qquad s=q^2 .
$$
The transverse angular weight $1/2$ is a model input. The scalar gap condition is $R(\Delta)=1$, with
$$
 R(\Delta)=\int_{-\Omega}^{\Omega}d\xi
  \int_{-\infty}^{\infty}\frac{d\nu}{2\pi}\,
  \frac{V_\Delta(\xi,\nu)}{\nu^2+\xi^2+\Delta^2}.
$$
The angular kernel may diverge at exactly $\xi=0$. The integral over energy is taken almost everywhere, so the value on that set is immaterial. The shell remains finite as part of the interaction model. The equation integrates all spatial transfers allowed by that shell and every internal frequency. The polar-angle change of variable gives the factor $1/(4k_Fp)$ (DS-B95).

<!-- CLAIMS: C-004 -->
For fixed $\Delta>0$, use $0\le\chi\le\chi_N$ and $K\ge0$. Then $D_{00}\le1/s$ and $W_T\le1/s+0.7$. The integral in $s$ is bounded by a constant times $1+|\log|\xi||$ near $\xi=0$, which is radially integrable. At large $|\nu|$ the fermion denominator supplies an integrable inverse square, independently of the angular upper bound. These estimates imply continuity of $R$ by domination on compact positive gap intervals. They also imply $R(\Delta)\to0$ at large gap by performing the frequency integral in the upper bound. Conversely, $D_{00}\ge1/(s+\chi_N)$ gives a positive constant lower bound for the angular density exchange throughout the finite shell. It follows that $R(\Delta)\to\infty$ as $\Delta\to0^+$ through the energy factor $\operatorname{arsinh}(\Omega/\Delta)$. Thus the equation has a positive solution with all auxiliary frequency and forward-transfer cutoffs removed (DS-B95).

## Numerical solution and scope

<!-- CLAIMS: C-005 -->
For the numerical integration write $\ell=\log(\Omega/\Delta)$. On the positive-energy half-shell use $\xi=\Delta\sinh u$ and $\nu=\Delta\cosh u\tan\theta$, where $0<u<\operatorname{arsinh}(\Omega/\Delta)$ and $0<\theta<\pi/2$, and use $\xi=-\Delta\sinh u$ for the negative-energy half. The two momenta $p$ are evaluated separately and the frequency integral is doubled by evenness. This absorbs the fermion denominator exactly. For each transfer angle use $\log s$ as integration coordinate. In the response loops map $x=x_\star\sinh t$ with $x_\star=\sqrt{4\Delta^2+\nu^2}/(v_Fq)$ to resolve a narrow forward angular response at small gap and transfer frequency (DS-B95).

<!-- CLAIMS: C-006 -->
The finest Rust grid gives $\ell\simeq28.652$ and $\Delta\simeq3.60\times10^{-14}$ in model units. The independent Gaussian quadrature yields $\ell\simeq28.638$. The two exchange terms at the root contribute about $0.46$ and $0.54$ to the gap condition. At $q=0.4$ and $|\nu|=0.08$ the conditional vertex factor is approximately $0.996147$. The figure shows both terms and the mesh dependence. No uniqueness theorem or certified numerical enclosure for the root is asserted. Momentum and frequency are integrated in this projection while the gap is represented by one constant and the vertex is determined by a prescribed auxiliary Gaussian covariance. The gap function and dressed vertex of the unrestricted microscopic action remain NOT COMPUTED (DS-B95).
