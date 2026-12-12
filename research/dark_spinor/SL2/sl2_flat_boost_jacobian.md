# The curvature Jacobian on an unbounded flat boost family

## Curvature and holonomy

<!-- CLAIMS: C-001 -->
Take a periodic four-dimensional lattice with $N$ sites per direction and $V=N^4$ sites. In time gauge the oriented coframe's time column lies along the frame time axis. Use a diagonal spatial coframe block $B=\operatorname{diag}(B_1,B_2,B_3)$, with positive entries in $\{4,5,6\}$ varying by site according to the replay. Hold the blocks fixed when differentiating in the links. Each link is a matrix in $\mathrm{SL}(2,\mathbb C)$ acting on vectors by its Lorentz representation (DS-G98h, DS-G98i).

<!-- CLAIMS: C-002 -->
Set spatial links to identity and temporal links to a common boost of rapidity $r\ge0$ in spatial direction one. Rapidity parametrizes the boost by diagonal entries $\cosh r$ and off-diagonal entries $\sinh r$ in its time–space block. Every plaquette, the transporter product around one elementary face, is identity. The holonomy, the product of the transporters around the periodic time cycle, has Lorentz trace $2+2\cosh(Nr)$. This trace is invariant under periodic frame changes. The zero-curvature set thus contains holonomies leaving every compact set (DS-G98i).

## Normal derivative

<!-- CLAIMS: C-003 -->
Let $G_j=\sum_{i,k}\epsilon_{ijk}\rho_{0i}\cdot B_k$, $H=\sum_{i<j,k}\epsilon_{ijk}\rho_{ij}\cdot B_k$, and $A=\sum_i(\operatorname{cof}B)_i\cdot X_{0i}$ be the shift, lapse and squared-spatial-radius coefficients. Here $B_k$ denotes column $k$, $\operatorname{cof}B=(\det B)B^{-\mathsf T}$, $\epsilon_{ijk}$ is the antisymmetric symbol, $\rho_{\mu\nu}$ is the axial vector of the spatial antisymmetric part of the plaquette, and $X_{\mu\nu}$ is the symmetric time–space part. For the derivative divide both curvature vectors by the common linear factor two, leaving the rotation and boost generator coefficients. This fixed normalization sets the additive constant in the reported logarithm (DS-G98h, DS-G98i).

<!-- CLAIMS: C-004 -->
A tangent variation of a link is written by right translation as $\delta U=XU$, with $X$ in the Lorentz Lie algebra. Choose a right-invariant metric for which the boost generators $K_i$ and rotation generators $J_i$ are orthonormal. Here $K_i$ has positive equal entries in the $0i$ and $i0$ positions, and $J_i$ has positive entry in the cyclic spatial pair and negative entry in its reverse. The time-space plaquette variation is the difference of the two temporal link variations plus $\operatorname{Ad}(U_0)X_{x+\hat0,i}-X_{xi}$, with $\operatorname{Ad}(U_0)X=U_0XU_0^{-1}$. The spatial faces use ordinary forward differences (DS-G98i).

<!-- CLAIMS: C-005 -->
The boosted adjoint multiplies $K_2+J_3$ and $K_3-J_2$ by $e^r$, multiplies $K_2-J_3$ and $K_3+J_2$ by $e^{-r}$, and fixes $K_1,J_1$. With diagonal $B$, the growing contribution to $A$ equals $-B_1$ times that to $G_1$. Thus the derivative in rows $(e^{-r}G,H,A+B_1G_1)$ has a finite limit. In the boosted parts of the last row, face $01$ contributes $K_1$, face $02$ contributes the contracting coefficient on $K_2-J_3$, and face $03$ contributes the coefficient on $K_3+J_2$. The expressions for these rows are polynomial in $t=e^{-r}$ (DS-G98i).

<!-- CLAIMS: C-006 -->
If $M(r)$ is the original derivative and $\widetilde M(r)$ the rescaled one, the normal Jacobian is $\mathcal J(r)=\sqrt{\det(M(r) M(r)^{\mathsf T})}$. It converts the volume in normal directions into volume in constraint coordinates. The row rescaling has determinant $e^{-3Vr}$, and adding $B_1G_1$ to $A$ has determinant one. It follows that $\mathcal J(r)=e^{3Vr}\sqrt{\det(\widetilde M(r)\widetilde M(r)^{\mathsf T})}$. The limiting rescaled rows have full ranks $80$ and $405$ at $N=2$ and $N=3$, verified by integer elimination modulo $101$. Wolfram independently finds rank $80$ over the rationals and verifies a limiting rescaled logarithm of $174.871741597292$ at $N=2$ (DS-G98i).

<!-- CLAIMS: C-007 -->
![Logarithm of the normal Jacobian after subtracting the explicit $3Vr$ term (DS-G98i).](sl2_flat_boost_jacobian_figure.pdf)

<!-- CLAIMS: C-008 -->
The family reaches arbitrarily large rapidity through regular configurations, and on this family the inverse normal Jacobian decays as a constant times $e^{-3Vr}$. Integrated tail control also needs bounds on nearby configurations, on tangential volume, and on other noncompact directions (DS-G98i).
