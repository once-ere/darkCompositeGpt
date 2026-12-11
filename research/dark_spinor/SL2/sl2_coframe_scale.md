# A fluctuating coframe scale in the two-face SL2 damping limit

## Definition of the restricted coframe integral

<!-- CLAIMS: C-001 -->
Take the tree-fixed graph of two adjacent timelike faces. A coframe is the matrix that maps coordinate components to Lorentz-frame components. At all six vertices set it to $e=s I_4$, with $I_4$ the identity and $0<s<1$ a shared dimensionless scale. Integrate this single scale with prescribed probability density $(\alpha+1)s^\alpha\,ds$, where $\alpha>-1$. This particular projection permits scales arbitrarily close to the degenerate endpoint $s=0$, while each integrated coframe is invertible. Set the cosmological term to zero and omit the matter action. The determinant factor $s^4$ and the two inverse coframes in the curvature action leave a face weight proportional to $s^2$. Define $\gamma=a^2/(2\kappa)>0$, where $a$ is the lattice spacing and $\kappa$ the gravitational coupling (DS-G97f, DS-G97k, DS-G97l).

<!-- CLAIMS: C-002 -->
Let $\epsilon>0$ be the common damping parameter. The timelike unit normals remain equal for every $s$. The five tree damping weights each equal $e^{-\epsilon}$. The two top edges integrate independently at fixed $s$ and have the same single-face strength $\gamma s^2$. Write $I_\epsilon(c)$ for the angularly averaged one-face partition integral with strength $c>0$. If $K_j$ is the modified Bessel function of the second kind of order $j$, the integrated two-face factor is
$$
Z_{\epsilon,\alpha}=e^{-5\epsilon}(\alpha+1)
 \int_0^1 s^\alpha I_\epsilon(\gamma s^2)^2\,ds,\qquad
I_\epsilon(c)=\frac{K_0(\epsilon)-K_0(\sqrt{\epsilon^2+4c^2})}{2c^2}.
$$
Both implementations evaluate this scalar coframe average (DS-G97h, DS-G97k, DS-G97l).

## Damping removal at fixed lattice spacing

<!-- CLAIMS: C-003 -->
Use the ratio $b=\gamma s^2/\epsilon$ and define $F_\epsilon(b)=\epsilon^2 I_\epsilon(\epsilon b)$. At fixed $b>0$ its limit is $F(b)=\log(1+4b^2)/(4b^2)$. For $t>0$, $K_0(t)>0$, $K_0'(t)=-K_1(t)$, and $(tK_1(t))'=-tK_0(t)$. Since $tK_1(t)\to1$ as $t\to0^+$, integration of $K_1$ over $[\epsilon,\epsilon\sqrt{1+4b^2}]$ gives $0\leq F_\epsilon(b)\leq F(b)$. These properties yield the asymptotic behavior by separating three ranges of the density exponent $\alpha$ (DS-G97h, DS-G97l).

<!-- CLAIMS: C-004 -->
For $-1<\alpha<7$, substituting $s=(\epsilon b/\gamma)^{1/2}$ gives
$$
\lim_{\epsilon\to0^+}\epsilon^{(7-\alpha)/2} Z_{\epsilon,\alpha}
 =\frac{\alpha+1}{2\gamma^{(\alpha+1)/2}}
   \int_0^\infty b^{(\alpha-1)/2}F(b)^2\,db .
$$
The bound by $F(b)$ justifies dominated convergence. At zero $F(b)$ tends to one, and at infinity it decays as $\log(2b)/(2b^2)$. For $\alpha=5$, integration by parts gives $\int_0^\infty b^2F(b)^2\,db=(\pi/2)\log 2$. The coefficient of $\epsilon^{-1}$ is then $3\pi\log 2/(2\gamma^3)$ (DS-G97l).

<!-- CLAIMS: C-005 -->
Let $L_\epsilon=\log(1/\epsilon)$ for $0<\epsilon<1$. At $\alpha=7$, the transformed integral is proportional to $\int_0^{\gamma/\epsilon} b^3F_\epsilon(b)^2\,db$. On $1\leq b\leq\gamma/\epsilon$, the small-argument logarithm of $K_0$ gives $F_\epsilon(b)=[\log b+O_\gamma(1)]/(2b^2)$. Here $O_\gamma(1)$ stays uniformly bounded at fixed $\gamma$, because $K_0(t)+\log t$ is bounded on $0<t\leq\sqrt{1+4\gamma^2}$. The leading radial integrand is $(\log b)^2/(4b)$ and the integral grows as $L_\epsilon^3/12$. The interval $0<b<1$ contributes a bounded value. Inserting the prefactor gives
$$
\lim_{\epsilon\to0^+}\frac{Z_{\epsilon,7}}{L_\epsilon^3}=\frac{1}{3\gamma^4}.
$$
This extra logarithm comes from integration over the shrinking coframe scales (DS-G97l).

<!-- CLAIMS: C-006 -->
For $\alpha>7$, at each fixed $s>0$ the ratio $I_\epsilon(\gamma s^2)/L_\epsilon$ tends to $1/(2\gamma^2s^4)$. Also $I_\epsilon(\gamma s^2)\leq K_0(\epsilon)/(2\gamma^2s^4)$. Consequently the normalized integrand is bounded by a constant times $s^{\alpha-8}$, which is integrable. Dominated convergence gives
$$
\lim_{\epsilon\to0^+}\frac{Z_{\epsilon,\alpha}}{L_\epsilon^2}
 =\frac{\alpha+1}{4\gamma^4(\alpha-7)}.
$$
At $\alpha=9$ this equals $5/(4\gamma^4)$ (DS-G97h, DS-G97l).

## What the calculation determines

<!-- CLAIMS: C-007 -->
At $\gamma=0.7$, the limiting coefficients for $\alpha=5,7,9$ are approximately $9.52297124$, $1.38831043$, and $5.20616410$, for the power divergence, cubic logarithm, and squared logarithm respectively. The figure shows the numerical approach using the indicated rescalings. The weight $(\alpha+1)s^\alpha$ is an assumption of this scale projection. The calculation does not derive that weight from the full coframe Lebesgue integral or integrate the relative Lorentz orientations. The complete fluctuating-link and fluctuating-coframe measure and its quantum continuum limit remain NOT COMPUTED here (DS-G97l).
