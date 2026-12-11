# Positive screened denominators at every Euclidean transfer

## The reference response

<!-- CLAIMS: C-001 -->
Use the charge-one parabolic paired band and straight-segment gap gauging of DS-B99g. The fermion momentum is $P=(p_0,\mathbf p)$, and a probe transfers $Q=(\eta,\mathbf q)$. Put $q=|\mathbf q|$, choose the first spatial axis along $\mathbf q$, and let $p_y$ be the momentum component along a perpendicular axis. For $q=0$ choose any orthogonal spatial axes. Let $m=3$, $k_F=2$, $\xi=(|\mathbf p|^2-k_F^2)/(2m)$, $b(P)=\exp(-p_0^2-|\mathbf p|^2)$, and $\Delta_d(P)=\Delta_0+d\,b(P)$ with $\Delta_0=0.03$ and $0\le d\le0.01$. The symbol $\chi_d$ denotes the density polarization and $K_{T,d}$ the polarization for one transverse probe. The subscript zero denotes the constant-gap reference (DS-B99f, DS-B99g, DS-B99h).

<!-- CLAIMS: C-002 -->
The spectral form of $\chi_0$ is nonnegative because its angular numerator is one minus the scalar product of two unit vectors. For the transverse term, define $E(x)=\sqrt{x^2+\Delta_0^2}$, $h(x)=x/E(x)$ and $\xi_\pm=\xi(\mathbf p\pm\mathbf q/2)$. At zero transfer frequency the paramagnetic factor in the transverse bubble has the exact form (DS-B99h).

<!-- CLAIMS: C-003 -->
$$
 \frac{1-(\xi_+\xi_--\Delta_0^2)/(E(\xi_+)E(\xi_-))}
 {E(\xi_+)+E(\xi_-)}
 = \frac{h(\xi_+)-h(\xi_-)}{\xi_+-\xi_-}.
$$

<!-- CLAIMS: C-004 -->
The right side is interpreted by continuity when the two arguments coincide. It equals the average of $h'((1-u)\xi_-+u\xi_+)$ over $0\le u\le1$. Set $\mathbf p'=\mathbf p+(u-\tfrac12)\mathbf q$. The argument is then $\xi(\mathbf p')+q^2u(1-u)/(2m)$, and $p_y'=p_y$. For each $u$, integrate the factor $(p_y/m)^2 h'(\xi+c)$ over $\mathbf p$ with $c=q^2u(1-u)/(2m)\ge0$. Integration by parts in $p_y$ equals the integral of $(1-h(\xi+c))/m$. The boundary term is zero since $1-h(\xi+c)$ decays as $|\mathbf p|^{-4}$. The last integral decreases with $c$, because $h$ is increasing. At $c=0$ it is the absolute empty-state-subtracted contact. Therefore the static transverse bubble is at most the contact. A nonzero real $\eta$ decreases the paramagnetic factor by the multiplier $(E_++E_-)^2/[\eta^2+(E_++E_-)^2]$. It follows that $K_{T,0}(\eta,q)\ge0$ for all real transfer frequencies and wave numbers (DS-B99f, DS-B99h).

## A bound on the full finite response difference

<!-- CLAIMS: C-005 -->
Use the matrix operator norm, meaning the largest factor by which a matrix can increase the Euclidean norm of a vector. Define $A(P)=p_0^2+\xi(\mathbf p)^2+\Delta_0^2$. The two-component propagators satisfy $\|G_d\|\le1/\Delta_0$ and $\|G_d-G_0\|\le d\,b/A$. The first estimate follows by diagonalizing the self-adjoint two-component band matrix, and the second from the resolvent identity, using $\Delta_d\ge\Delta_0$. Put $c_0=1$, $c_T=|p_y|/m$, and let $B_j$ bound $\int c_j^2 b/A$ with four-momentum measure $d^4P/(2\pi)^4$. Shifts along $Q$ leave the two factors $c_j$ unchanged. In the bubble, first change the propagators at fixed bare vertices and then change the two vertices at the new propagators. The propagator part is bounded by $4dB_j/\Delta_0$ by the matrix trace bound $|\operatorname{Tr}M|\le2\|M\|$ (DS-B99c, DS-B99h).

<!-- CLAIMS: C-006 -->
Let the straight-segment single-vertex correction be $\delta V_j=2d\,\tau_1\int_{-1/2}^{1/2}(P+tQ)_j b(P+tQ)\,dt$, with time index $0$ or transverse index $T$. Its integrated norm is at most $L_1=d/(8\pi^{5/2})$ and its supremum norm is at most $M=d\sqrt{2/e}$. The integrated product $c_j\|\delta V_j\|$ is bounded by $J_0=L_1$ in the density direction and by $J_T=d/(16m\pi^2)$ in the transverse direction. These estimates follow from absolute Gaussian moments, after translating each shifted integration variable. The bubble change from the two vertices is therefore bounded by $2(2J_j+ML_1)/\Delta_0^2$ (DS-B99c, DS-B99h).

<!-- CLAIMS: C-007 -->
The new two-probe contact is an integral with parameter weight $1-|t|$ for $-1\le t\le1$, of total weight one. Its absolute integrand in the $j$th channel is bounded by $d[2+4(P+tQ)_j^2]b(P+tQ)$. After multiplying by the propagator bound and the trace factor, its contribution is at most $d/(2\pi^2\Delta_0)$. The density kinetic contact is absent from the inverse dispersion's second temporal derivative. The additional change from the transverse kinetic contact is bounded by $2dB_0/m$ using the propagator difference (DS-B99c, DS-B99h).

<!-- CLAIMS: C-008 -->
To bound $B_j$, drop the factor $e^{-p_0^2}$ and integrate over $p_0$ to get $\pi/\sqrt{\xi^2+\Delta_0^2}$. Split the spatial radius $r=|\mathbf p|$ at $R=3/2$. For $r\le R$ use $|\xi|\ge 7/24$. For $r>R$ use $\sqrt{\xi^2+\Delta_0^2}\ge\Delta_0$. Write $U_0=e^{-R^2}/(2R)$ and $U_n=R^{n-1}e^{-R^2}/2+(n-1)U_{n-2}/2$ for $n=2,4$. Integration by parts gives these upper bounds for $\int_R^\infty r^n e^{-r^2}dr$. Thus one can take $B_0=[\sqrt{\pi}/(4(7/24))+U_2/\Delta_0]/(4\pi^2)$ and $B_T=[3\sqrt{\pi}/(8(7/24))+U_4/\Delta_0]/(12\pi^2m^2)$, using the spherical average $p_y^2=r^2/3$ (DS-B99h).

## Consequence for screening and the transverse vertex

<!-- CLAIMS: C-009 -->
Summing the estimates gives $|\chi_d-\chi_0|<0.496$ and $|K_{T,d}-K_{T,0}|<0.130$ at every real Euclidean transfer, throughout $0\le d\le0.01$. Each estimated error increases with $d$, so the endpoint bounds suffice. Let $\kappa^2=\mu^2=0.09$, $g^2=0.16$, $f=0.7/[1+(\eta/0.15)^2]$, and $Z=(1+fg^2K_{T,d})^{-1}$. The density inverse $q^2+\kappa^2+g^2\chi_d$ is greater than $q^2+0.010$. The auxiliary inverse factor $1+fg^2K_{T,d}$ is greater than $0.985$. The transverse gauge inverse $q^2+\eta^2+\mu^2+g^2 Z K_{T,d}$ is greater than $q^2+\eta^2+0.068$. For the last bound, if $K_{T,d}<0$, use $Z<1/0.985$. Positive $K_{T,d}$ only increases the transverse inverse (DS-B99g, DS-B99h).

<!-- CLAIMS: C-010 -->
![Lower bounds on the density and transverse inverse offsets as the gap amplitude varies (DS-B99h).](sl2_screened_bounds_figure.pdf)

<!-- CLAIMS: C-011 -->
This proves positivity of the Gaussian exchange denominators over the continuum transfer domain for the entire stated interval of gap amplitudes. Consequently the weighted exchange integral is finite for this interval. It covers the numerical solution reported in DS-B99g, independently of how densely transfers are sampled. It concerns the chosen paired band and specified positive bare offsets. The result gives neither reflection positivity nor a microscopic noncompact gauge continuum (DS-B99g, DS-B99h).
