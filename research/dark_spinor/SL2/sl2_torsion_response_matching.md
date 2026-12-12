# Matching all three inverse responses about the torsion-derived saddle

## Matching conditions at fixed nonzero gap

<!-- CLAIMS: C-001 -->
Use a flat Euclidean theory with $N$ Dirac components, retaining the scalar and neutral pseudoscalar singlet channels of the Einstein–Cartan contact with coefficient $G=3\kappa/(16N)$. Here $\kappa$ is the gravitational coupling. Real auxiliary fields $\sigma,\pi$ enter the Dirac operator as $\sigma+i\gamma_5\pi$. Work at the homogeneous broken saddle $(\sigma,\pi)=(m,0)$ with $m>0$, chosen as one orientation of the parity-even projected determinant. Tune $\kappa$ so that the gap equation retains this $m$. Couple a unit-charge Abelian probe to the vector number current. This calculation keeps the leading fermion determinant in the large-$N$ expansion and uses that same $m$ in each channel (DS-B99m, DS-B99n, DS-B99o).

<!-- CLAIMS: C-002 -->
Let $s=Q^2$ for real Euclidean transfer $Q$, $x$ be a Feynman parameter in $[0,1]$, and $t=x(1-x)$. For regulator mass $\Lambda$, use squared mass shifts $j\Lambda^2$ with Pauli–Villars coefficients $(1,-2,1)$. Define
$I_\Lambda(x,s)=(16\pi^2)^{-1}\log[(m^2+t s+\Lambda^2)^2/((m^2+t s)(m^2+t s+2\Lambda^2))]$.
Write $J_\Lambda(s)=\int_0^1 I_\Lambda(x,s)\,dx$ and $J_{T,\Lambda}(s)=\int_0^1 t I_\Lambda(x,s)\,dx$. Per Dirac component, the regulated pair inverses at the saddle are $2(s+4m^2)J_\Lambda(s)$ and $2sJ_\Lambda(s)$. The vector-loop transverse inverse per component is $8s J_{T,\Lambda}(s)$. Each is a second derivative of the effective action in its indicated field direction (DS-B99n, DS-B99o).

<!-- CLAIMS: C-003 -->
Specify three independent finite data. Use $a>0$ for the zero-transfer amplitude inverse per component, $b>0$ for the phase inverse divided by $s$ at zero, and $c>0$ for the transverse inverse divided by $s$ at zero. These are renormalization conditions, meaning prescribed values of the regulated quantities that determine the local coefficients. A term $N q_\Lambda(\sigma^2+\pi^2-m^2)^2$ gives an amplitude shift $8Nm^2 q_\Lambda$ and preserves the saddle since its first derivative vanishes there. A term $N z_\Lambda[(\partial\sigma)^2+(\partial\pi)^2]/2$ shifts both pair inverses by $N z_\Lambda s$. The Maxwell coefficient per component adds $s\,g_{\Lambda}^{-2}$ to the transverse inverse. Thus take $q_\Lambda=a/(8m^2)-J_\Lambda(0)$, $z_\Lambda=b-2J_\Lambda(0)$ and $g_\Lambda^{-2}=c-8J_{T,\Lambda}(0)$. These coefficients are local subtractions and need not define a positive bare action (DS-B99n, DS-B99o).

## Removing the regulator at every fixed transfer

<!-- CLAIMS: C-004 -->
Define two finite functions
$D(s)=(8\pi^2)^{-1}\int_0^1\log[1+t s/m^2]\,dx$ and
$D_T(s)=(2\pi^2)^{-1}\int_0^1t\log[1+t s/m^2]\,dx$.
Subtracting the regulator integrals at zero leaves only these logarithms in the limit. The other two terms in each regulator sum are bounded by constants times $s/\Lambda^2$ on bounded intervals. Thus the matched quadratic inverses converge uniformly on compact transfer intervals (DS-B99o).

<!-- CLAIMS: C-005 -->
$$
 \frac{K_\sigma(s)}{N}=a+b s-(s+4m^2)D(s),\qquad
 \frac{K_\pi(s)}{N}=s[b-D(s)],\qquad
 \frac{K_T(s)}{N}=s[c-D_T(s)] .
$$

<!-- CLAIMS: C-006 -->
Here $\sigma$ and $\pi$ label amplitude and orientation fluctuations about the chosen saddle. The vector tensor is $(s\delta_{\mu\nu}-Q_\mu Q_\nu)[c-D_T(s)]$ per component. For $Q=(\eta,\mathbf q)$ its density entry is $|\mathbf q|^2[c-D_T(s)]$. The leading charge-one vertex is $i\gamma_\mu$ in this approximation. This is the same fermion mass and determinant in the gap, density and transverse calculations (DS-B99n, DS-B99o).

## All-transfer sign test

<!-- CLAIMS: C-007 -->
For the phase and vector inverses, division by $s>0$ gives strictly decreasing functions. Both start positive and become arbitrarily negative, because the logarithmic integrals grow without bound. For the amplitude inverse divided by $s$, it suffices to show that $(1+4m^2/s)D(s)$ increases. At a parameter value $0<t\le1/4$, let $y=s/m^2$ and $z=t y$. Multiply the derivative of $(1+4/y)\log(1+t y)$ with respect to $y$ by $y^2/4$. It becomes $z(1+z/(4t))/(1+z)-\log(1+z)$, which is at least $z-\log(1+z)>0$. The amplitude ratio $K_\sigma(s)/s$ is strictly decreasing since $a/s$ decreases. It tends to positive infinity at zero transfer and to negative infinity at large transfer, giving the same sign change as the phase and vector ratios. Each of the three inverses therefore has exactly one positive Euclidean zero for every choice $a,b,c>0$. Beyond its zero it is negative. This is a sign obstruction for this local matching of the projected quadratic theory (DS-B99o).

<!-- CLAIMS: C-008 -->
Set $m^2=1/4$, $a=0.05$, $b=0.02$, and $c=0.01$ in fixed reference units. The amplitude, phase and transverse zeros in $s$ are approximately $8.846186304299$, $6.509802224260$ and $2.927582336725$. Rust evaluates the subtracted integrals with two Gaussian orders. Wolfram uses the analytic unweighted logarithm and adaptive integration for the weighted one, and independently reconstructs the matched ratios by applying the counterterms at finite $\Lambda$ (DS-B99o).

<!-- CLAIMS: C-009 -->
![The matched amplitude, phase and vector inverses divided by Euclidean transfer squared (DS-B99o).](sl2_torsion_response_matching_figure.pdf)

<!-- CLAIMS: C-010 -->
This calculation completes the pointwise subtraction for the stated saddle and local quadratic matching conditions. It shows why the resulting transverse propagator has a pole on the real Euclidean loop domain and cannot directly be used as a positive covariance for the next vertex calculation. The full noncompact gauge dynamics, off-shell vertex feedback and the coupled momentum-dependent microscopic gap remain open (DS-B99o).
