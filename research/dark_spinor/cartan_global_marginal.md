# Global compact-test Cartan Abel marginal

## Regulated marginal

<!-- CLAIMS: C-001 -->
Fix an invertible oriented coframe and isotropic curvature with mixed coefficient $A>0$. Write the extra form as a real matrix $F=\begin{pmatrix}B&u\\v^{\mathsf T}&t\end{pmatrix}$ with $B$ a real $3\times3$ matrix, $u,v$ real three-vectors and $t$ a real scalar. Use the action $\alpha U_A(F)$ at $\alpha>0$, where $U_A=2A[(\operatorname{tr}F)^2-\operatorname{tr}(F^2)]+24\det F$. Use positive damping $\epsilon$ with the regulator $e^{-\epsilon\|F\|^2}$, where $\|\cdot\|$ is the entrywise Euclidean norm. Let $I_3$ be the identity matrix and $\operatorname{adj}B$ the transposed cofactor matrix. Define $d(B)=4A\operatorname{tr}B+24\det B$, $C(B)=4A I_3+24\operatorname{adj}B$, and $U_3(B)=2A[(\operatorname{tr}B)^2-\operatorname{tr}(B^2)]$. For a real $3\times3$ matrix $M$, its singular values are the nonnegative square roots of the eigenvalues of $M^{\mathsf T}M$. Its rank is the number of positive singular values. Rank two means one zero singular value, and rank one means two. A singular value that tends to zero as the matrix approaches a rank-deficient point is called soft. A value that stays bounded away from zero in the region considered is called hard. For example, $M=\operatorname{diag}(2,1,0)$ has singular values $2,1,0$ because it collapses the third axis. Set $\delta=2\epsilon/\alpha$. In the regulated integral a singular value $\sigma$ enters through the reciprocal factor $1/\sqrt{\sigma^2+\delta^2}$. At $\sigma=0$ that factor is $1/\delta$, which grows without bound as $\delta$ shrinks. Set $\rho_\epsilon(d)=\alpha e^{-\alpha^2d^2/(4\epsilon)}/(2\sqrt{\pi\epsilon})$, which has mass one in $d$. Integrating $t,u,v$ and dividing by $(2\pi/\alpha)^4$ gives the remaining density (DS-G99v)
$$
\frac{\rho_\epsilon(d(B))\,e^{i\alpha U_3(B)-\epsilon\|B\|^2}}
{\sqrt{\det(C(B)^{\mathsf T}C(B)+\delta^2 I_3)}} .
$$

## Classification on the scalar constraint

<!-- CLAIMS: C-002 -->
Set $B=\sqrt{A/6}\,X$, $\tau=\operatorname{tr}X$, $D=\det X$, $s_2=\operatorname{tr}(\operatorname{adj}X)$, $g=\tau+D$, and $J=I_3+\operatorname{adj}X$. Then $d=4A\sqrt{A/6}\,g$ and $C=4AJ$, so the ranks of $C$ and $J$ agree. Within the constraint $d=0$, a rank stratum is the set of matrices $B$ for which $C$ has the same rank. The derivative $dg$ is $\operatorname{tr}(J\,dX)$. It is nonzero everywhere since $J=0$ would imply $\det(\operatorname{adj}X)=-1$, whereas the real determinant identity gives $D^2$. The determinant $h=\det J$ equals $1+s_2+Dg$. On $g=h=0$, the characteristic polynomial of $X$ is $(z-\tau)(z-1)(z+1)$ for scalar $z$ (DS-G99y).

<!-- CLAIMS: C-003 -->
Transversality here means that the differentials of $g$ and $h$ are linearly independent. On $g=h=0$, subtracting $D\,dg$ from $dh$ leaves $ds_2=\operatorname{tr}[(\tau I-X)\,dX]$. If $dg$ and $dh$ were dependent, $\tau I-X=cJ$ for a real $c$. The identity $JX=X+D I$ then implies $J(X+cI)=0$. When $J$ has rank two this forces $\operatorname{rank}(X+cI)\le1$. For $\tau\ne\pm1$ the eigenvalues are distinct, and for $\tau=\pm1$ this bound forces a two-dimensional repeated eigenspace. Call the repeated case a Jordan case if the eigenspace is one-dimensional, and semisimple if it is two-dimensional. In the semisimple case $X$ is similar over the reals to $\operatorname{diag}(s,s,-s)$ with $s=\pm1$, where $J$ has rank one. This proves transversality everywhere on the rank-two stratum, including the Jordan cases (DS-G99y).

<!-- CLAIMS: C-004 -->
At each rank-one point, the repeated eigenvalue must be semisimple. Indeed $X$ is invertible at rank one because a singular $X$ has adjugate of rank at most one and $I+\operatorname{adj}X$ then has rank at least two. At rank one and $g=0$ the identity $JX=X-\tau I$ gives an eigenspace of dimension two, so the same two diagonal representatives exhaust the rank-one classes. Near a representative write the repeated $2\times2$ block as $P$ and the last diagonal entry as $z$. The scalar equation solves for $z$ since its derivative is $1+\det P=2$ there. At zero off-diagonal blocks the differential of the scalar equation at the representative gives $2\,dz=0$ on $g=0$. The linearization of the soft block $I_2+z\operatorname{adj}_2 P$ at fixed $g$ is $-s\,\operatorname{adj}_2(dP)$, an invertible map on all four entries. For a general similar representative, conjugation is invertible on both the kernel and the quotient by the image of $J$. Thus it preserves surjectivity of the derivative from $g=0$ to maps from that kernel into the quotient. Orthonormal frames for the separated hard singular value identify those maps with the entries of the soft block $H$. There is therefore a valid soft-matrix chart at every rank-one point (DS-G99x, DS-G99y).

## Subtraction on all compact tests

<!-- CLAIMS: C-005 -->
For any smooth compactly supported test $\psi(B)$, form the regulated normalized pairing $T_{\alpha,\epsilon}(\psi)$ with the density above. Cover its intersection with $d=0$ by a finite partition with regular, rank-two and rank-one charts. At rank two use coordinates $(d,s_0)$ transverse to the singularity, where $s_0=\det C/(\sigma_1\sigma_2)$ and $\sigma_1,\sigma_2$ are the two hard singular values. Their product is smooth and positive. Thus $|s_0|$ is the soft singular value. In each singular chart, use $d$ as an independent coordinate alongside the soft coordinate or soft matrix. Replace only the smooth factors at $d$ by their values at zero and integrate $\rho_\epsilon$. The error is $O(\sqrt\epsilon\log(1/\delta))$ at fixed $\alpha$. The one-variable kernel $(s_0^2+\delta^2)^{-1/2}$ has the logarithmic coefficient twice the remaining test density at $s_0=0$ (DS-G99v, DS-G99w, DS-G99y).

<!-- CLAIMS: C-006 -->
At rank one write the soft matrix as $H=r\Omega$ where the Frobenius radius $r$ is the square root of the sum of the four squared entries of $H$, and $\Omega=H/r$ lies on the unit three-sphere. The radial weight for the two soft factors is $r\,dr$. The angular kernel is $[(\det\Omega)^2+(\delta/r)^2(1+(\delta/r)^2)]^{-1/2}$. Near its zero set the determinant is a smooth angular coordinate. Set $\eta=(\delta/r)\sqrt{1+(\delta/r)^2}$. Subtract the angular test value at the determinant zero in each chart. Dividing the test difference by the absolute value of that coordinate gives a bounded integrand, uniformly for $r$ on the compact support. The constant part supplies $L(r)\ln(1/\eta)$, with a bounded angular coefficient $L(r)$, and the remaining angular integral converges by domination. The difference $\ln(1/\eta)-\ln(1/\delta)$ is $\ln r-\frac12\ln(1+(\delta/r)^2)$. Both terms are integrable against $r\,dr$ on $r\ge\delta$, uniformly as $\delta	o0$. The ball $r<\delta$ contributes $O(\delta^2)$ and its omitted logarithmic coefficient times $\ln(1/\delta)$ is $O(\delta^2\ln(1/\delta))$. The same single logarithmic subtraction gives a finite limit at rank one. Away from $d=0$ on a compact set the Gaussian suppresses any inverse power of $\delta$ (DS-G99v, DS-G99x, DS-G99y).

<!-- CLAIMS: C-007 -->
These charts give the same global logarithmic coefficient $R_\alpha$ and finite part $S_{\alpha,\sigma}$ for every partition, since both are limits of the same numerical pairings. For a dimensionless scale $\sigma>0$ define
$$
R_\alpha(\psi)=\lim_{\epsilon\to0^+}
 \frac{T_{\alpha,\epsilon}(\psi)}{\log(1/\delta)},\qquad
S_{\alpha,\sigma}(\psi)=\lim_{\epsilon\to0^+}
 \left[T_{\alpha,\epsilon}(\psi)-R_\alpha(\psi)\log(\sigma/\delta)\right].
$$
The bounds use only finitely many test derivatives on each fixed compact set, so both limits are distributions on the nine real entries of $B$. Under a change $\sigma\to\sigma'$ the finite part shifts by $-R_\alpha(\psi)\log(\sigma'/\sigma)$. A finite test phase is included inside $R_\alpha$. Rescaling the positive damping leaves a nonzero logarithmic divergence on a test supported close to a rank-two point. It changes the finite constant at a fixed reference subtraction when the logarithmic residue is nonzero. For example the integral of $(s_0^2+c^2\delta^2)^{-1/2}$ on $[-1,1]$ after subtracting $2\log(2/\delta)$ tends to $-2\log c$ for $c>0$ (DS-G99v, DS-G99w, DS-G99x, DS-G99y, DS-G99z).

## Scope

<!-- CLAIMS: C-008 -->
This construction fixes the coframe and isotropic-curvature background and tests the reduced matrix against a compactly supported function. It specifies the subtraction scale and proves consistency over all such matrix charts. A positive Euclidean norm imposed on Lorentz-frame matrix entries changes under a boost. For example conjugating $\operatorname{diag}(1,0)$ by the two-dimensional boost with entries $5/4$ on the diagonal and $3/4$ off diagonal changes its squared Frobenius norm from $1$ to $289/64$ (DS-G99z).

<!-- CLAIMS: C-009 -->
The global internal gauge measure over fluctuating coframes and links, removal of the compact-test restriction and continuum limit of the interacting theory remain NOT COMPUTED.
