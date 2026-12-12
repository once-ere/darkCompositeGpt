# Spectral separation of the Euclidean poles in the torsion saddle

## Analytic continuation of the matched responses

<!-- CLAIMS: C-001 -->
Use the matched amplitude, phase, and transverse vector inverses from DS-B99o, per Dirac component. These are the second variations about the projected homogeneous saddle with fermion gap $m>0$. Let $z$ denote the complex continuation of the Euclidean transfer squared $Q^2$, let $x\in[0,1]$ be the Feynman parameter, and write $t=x(1-x)$. Define $D(z)$ and $D_T(z)$ as the integrals of the principal logarithm $\log(1+t z/m^2)$ with respective weights $1/(8\pi^2)$ and $t/(2\pi^2)$. The principal logarithm has imaginary part in $(-\pi,\pi)$ away from its negative-real cut. Put $\nu_0=4m^2$. The integrated functions are analytic off $(-\infty,-\nu_0]$. Write $a>0$ for the original zero-transfer amplitude inverse and $b,c>0$ for the phase and transverse slopes. Here assume $a>\nu_0 b$, which includes the benchmark of DS-B99o (DS-B99o, DS-B99q).

<!-- CLAIMS: C-002 -->
Let $k_j(z)$ be the three matched inverses per component and $P_j(z)=1/k_j(z)$ the corresponding covariances, for $j=\sigma,\pi,T$. Define $h_j(z)=k_j(z)/z$ away from zero (DS-B99o, DS-B99q).

<!-- CLAIMS: C-003 -->
$$
 h_\sigma(z)=a/z+b-(1+\nu_0/z)D(z),\qquad
 h_\pi(z)=b-D(z),\qquad h_T(z)=c-D_T(z).
$$


<!-- CLAIMS: C-004 -->
For $\operatorname{Im}z>0$, the logarithmic integrals have positive imaginary parts. The amplitude term $(1+\nu_0/z)D(z)$ also does. Writing $y=z/m^2$, its parameter integrand is $\int_0^t(y+4)/(1+u y)\,du$, as in DS-B99p. The imaginary part of the ratio in the integrand is $(1-4u)\operatorname{Im}y/|1+u y|^2$, positive away from the endpoint $u=1/4$. Since $a/z$ has negative imaginary part, each $h_j(z)$ has strictly negative imaginary part in the upper half plane and cannot vanish there. Complex conjugation gives the same absence of zeros in the lower half plane. For real $-\nu_0<z<0$, the logarithms are negative, and $a+bz>0$. Hence $k_\sigma$ is positive and the phase and vector ratios are positive there. The only poles off the cut are the unique positive Euclidean poles $p_j$ of DS-B99o and the phase and vector poles at zero. The residue at $p_j$ is $r_j=1/[p_j h'_j(p_j)]<0$. The residues at zero are $Z_\sigma=0$, $Z_\pi=1/b$, and $Z_T=1/c$ (DS-B99o, DS-B99p, DS-B99q).

## Continuous spectral density and isolated poles

<!-- CLAIMS: C-005 -->
For $\nu>\nu_0$ let $\varrho_j(\nu)=-\operatorname{Im}P_j(-\nu+i0)/\pi$. The notation $i0$ indicates the limit from positive imaginary part. For such $\nu$, define $U_j(\nu)=\operatorname{Re}h_j(-\nu+i0)$ and $V_j(\nu)=-\operatorname{Im}h_j(-\nu+i0)$. Then $\varrho_j=V_j/[\pi\nu(U_j^2+V_j^2)]$. The logarithm has imaginary part $\pi$ exactly on the parameter interval where $1-\nu t/m^2<0$. Thus $V_\pi=\operatorname{Im}D$, $V_T=\operatorname{Im}D_T$, and $V_\sigma=(1-\nu_0/\nu)\operatorname{Im}D$, all positive. If $\beta=\sqrt{1-\nu_0/\nu}$ and $L=\log[(1+\beta)/(1-\beta)]$, integration in $|2x-1|$ gives these cut values (DS-B99q).

<!-- CLAIMS: C-006 -->
$$
\begin{aligned}
 D(-\nu+i0)&=\frac{-2+\beta L+i\pi\beta}{8\pi^2},\\
 D_T(-\nu+i0)&=\frac{-16/9+2\beta^2/3+(\beta-\beta^3/3)(L+i\pi)}{8\pi^2}.
\end{aligned}
$$

<!-- CLAIMS: C-007 -->
For the real parts one integrates $\log|u^2-\beta^2|$ and $u^2\log|u^2-\beta^2|$ from $0$ to $1$, with the constant logarithm $\log(\nu/\nu_0)$ included. Splitting at $u=\beta$ gives the displayed formulas by integration by parts (DS-B99q).

<!-- CLAIMS: C-008 -->
The two loops extend continuously to the finite cut endpoint: after setting $u=|2x-1|$, their only local singularity is a logarithm of $u^2$ plus a parameter tending to zero, whose integral converges by uniform local integrability. At the endpoint $k_\sigma(-\nu_0)=a-\nu_0 b>0$ and the phase and vector inverses also stay nonzero. Thus the small contour around the endpoint gives zero. The discontinuity density is integrable. It is bounded at the threshold under the stated inequality on $a$, and is $O(1/[\nu\log^2\nu])$ as $\nu\to\infty$. For large $|z|$, each loop has real part growing at least as a positive constant times $\log |z|$. A uniform lower bound follows by splitting the integral at $t=2m^2/|z|$. Above this value, $|1+t z/m^2|\ge t|z|/(2m^2)$, and the integral of $\log t$ is finite. Below this value, the lower bound $\log|1-t|z|/m^2|$ has an integrable singularity in a parameter interval of length $O(1/|z|)$. The large complex contour contribution vanishes for $P_j(z)=O(1/(|z|\log |z|))$. Cauchy's formula around the cut and the simple poles therefore gives (DS-B99q).

<!-- CLAIMS: C-009 -->
$$
 P_j(z)=\frac{Z_j}{z}+\frac{r_j}{z-p_j}+
         \int_{\nu_0}^{\infty}\frac{\varrho_j(\nu)}{z+\nu}\,d\nu .
$$


<!-- CLAIMS: C-010 -->
Along positive $s=z\to\infty$, $sP_j(s)\to0$. Since the cut mass is finite, multiplying the representation by $s$ gives $Z_j+r_j+\int_{\nu_0}^\infty\varrho_j(\nu)d\nu=0$. Subtracting the isolated term yields the covariance $P_j^+(z)=P_j(z)-r_j/(z-p_j)$. Its singularity at $p_j$ is removable. Its value at every $s>0$ is strictly positive, as a sum of a massless term and an integral of positive free covariances. At fixed nonzero spatial momentum, each scalar kernel $1/(s+\nu)$ has time covariance proportional to $e^{-\sqrt{|\mathbf k|^2+\nu}|v|}$. For scalar time reflection with sign $+1$, its positive-time matrix is an outer product with a positive coefficient. Integration with the derived weights therefore gives scalar reflection positivity for the amplitude and phase two-point functions. Integrating the positive forms over spatial momenta is legitimate also for the massless phase term, because $1/(2|\mathbf k|)$ is locally integrable in three dimensions. For the gauge channel the representation is for the scalar transverse coefficient (DS-B99p, DS-B99q).

## Check and interpretation

<!-- CLAIMS: C-011 -->
With $m^2=1/4$, $a=0.05$, $b=0.02$, and $c=0.01$, the three pole residues are approximately $-69.39929248$, $-103.65838704$, and $-172.89109318$. Their cut masses are $69.39929248$, $53.65838704$, and $72.89109318$. At $s=4$, $P_j^+(4)$ is $(4.82505193,14.92448901,28.76167926)$ in amplitude, phase, and transverse order. The replays compare direct pole subtraction with the independent cut integrals, verify the total spectral masses, and evaluate the timelike logarithms across their parameter zeros (DS-B99q).

<!-- CLAIMS: C-012 -->
![Positive covariances obtained from the massless residues and the continuous cut (DS-B99q).](sl2_torsion_spectral_response_figure.pdf)

<!-- CLAIMS: C-013 -->
The subtraction keeps the phase and vector residues at zero, and hence their inverse slopes. It changes the amplitude curvature because $P_\sigma^+(0)=1/a+r_\sigma/p_\sigma$. The modification to the inverse is nonlocal: the original inverse grows as a negative constant times $s\log s$, whereas $1/P_j^+(s)$ grows as $s/(-r_j)$. Their difference cannot be a polynomial in $s$. This calculation supplies a positive spectral response for the projected saddle under that prescription. A common microscopic action that produces it together with the momentum-dependent gap and transverse vertex feedback remains undetermined (DS-B99q).
