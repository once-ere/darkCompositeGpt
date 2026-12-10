# Lord Section 4: auxiliary-field and volume-form signs

## Conventions

<!-- CLAIMS: C-001 -->
Use four-component Dirac matrices in signature $(+---)$ and ordinary trace. Let $d_a$ be a directional derivative, let $D_a=d_a-\Gamma_a$ on spinors, and let an active change act as $\psi'=S\psi$. The bivector is $\gamma_{bc}=[\gamma_b,\gamma_c]/2$. Lord's auxiliary coefficient $a_{abc}$ is antisymmetric in $b,c$. In his Eq. (4-15), use the full sum $\Gamma_a=(g/2)a_{abc}\gamma^{bc}$ with nonzero coupling $g$. The inverse is $a_{abc}=-(4g)^{-1}\operatorname{tr}(\gamma_{bc}\Gamma_a)$ (L-D11 and L-D17).

## Local coefficient shift, Eq. (4-32)

<!-- CLAIMS: C-002 -->
Keep the frame derivative $d_a$ fixed as in Lord's Eq. (4-30) and let $\gamma'_b=S\gamma_bS^{-1}$. Write $K_a=(d_aS)S^{-1}$, so $Sd_a(S^{-1})=-K_a$. The sign in $D_a$ and the derivative of $S\psi$ require $\Gamma'_a=S\Gamma_aS^{-1}+K_a$ (L-D07). Extract the new coefficients with the primed bivector. Cyclicity of trace returns the old coefficients from the homogeneous part. The remaining shift is (L-D17)
$$
a'_{abc}=a_{abc}-\frac{1}{4g}\operatorname{tr}(\gamma'_{bc}K_a)
=a_{abc}+\frac{1}{4g}\operatorname{tr}\!\left[\gamma'_{bc}\,S d_a(S^{-1})\right].
$$
The printed Eq. (4-32) on p. 436 uses $-1/g$ multiplying the trace with $S d_a(S^{-1})$. At a point where $S=I_4$, checking this printed shift gives minus four times the correct one for a nonzero generator. For example, at $S=I_4$ take $K_a=\gamma^{12}/2$ and $g=1$. Then $\operatorname{tr}(\gamma_{12}K_a)=-2$. The corrected shift of $a_{a12}$ is $1/2$. The printed shift is $-2$ (L-D17).

<!-- CLAIMS: C-003 -->
Equation (4-16), on p. 435, has a separate index problem. Its first term shows two inverse Lorentz matrices followed by $a_{efg}$, leaving $g$ unpaired and omitting the free index $c$. For a constant Lorentz change of frame, let $R_a{}^e$ convert each lower frame index and let $L$ be the corresponding spin matrix in the transformation specified in Lord's Eq. (4-22). Apply the same inverse trace to $\Gamma'_a=R_a{}^e L\Gamma_eL^{-1}+(d'_aL)L^{-1}$, where $d'_a=R_a{}^e d_e$. The homogeneous term is $R_a{}^eR_b{}^fR_c{}^h a_{efh}$, because $\gamma'_{bc}=R_b{}^fR_c{}^h L\gamma_{fh}L^{-1}$. The local shift then uses the corrected primed inverse trace. The explicit program witness L-D17 checks the frame-fixed specialization. A separate nonidentity frame witness is **NOT COMPUTED** here.

## Derivative trace, Eqs. (4-21) and (4-23)

<!-- CLAIMS: C-004 -->
The corrected ordinary-trace contribution to the frame connection is $M_{ba}{}^e=\tfrac14\operatorname{tr}[(d_a\gamma_b)\gamma^e]$. At fixed derivative frame, the derivative of $\gamma'_b$ is $S(d_a\gamma_b)S^{-1}+[K_a,\gamma'_b]$. Thus the homogeneous part of $M$ is unchanged, and its inhomogeneous part is (L-D18)
$$
\frac14\operatorname{tr}\!\big([K_a,\gamma'_b]\gamma'{}^e\big)
=\frac12\operatorname{tr}(K_a\gamma'_b{}^e),
\qquad \gamma'_b{}^e=\frac12[\gamma'_b,\gamma'{}^e].
$$
To pass from the first expression to the second, move the last matrix in the second trace term cyclically to the front and combine the two gamma products. The auxiliary contribution $2g a'_{ab}{}^e$ changes by minus precisely this trace. Therefore the corrected expression $C_{ba}{}^e=2g a_{ab}{}^e+M_{ba}{}^e$ remains invariant under the frame-fixed local spin change (L-D18). In terms of $S d_a(S^{-1})$ the derivative shift has a minus sign.

## Volume form, Eq. (4-25)

<!-- CLAIMS: C-005 -->
Let $\epsilon_{abcd}$ be the completely antisymmetric volume components with $\epsilon_{0123}=1$ in the chosen frame. For fixed $e$, let the matrix $B$ have entries $B_a{}^f=C_{ae}{}^f$. The connection insertion into the first slot is $B_a{}^f\epsilon_{fbcd}$ and the other three slots give the corresponding insertions. The whole sum equals $\operatorname{tr}(B)\epsilon_{abcd}$. One proof is to differentiate $\det(I_4+sB)\epsilon_{abcd}$ at $s=0$ (L-D19).

<!-- CLAIMS: C-006 -->
A covariant derivative subtracts each lower-index connection insertion by Eq. (4-17). The constituent sum for $D_e\epsilon_{abcd}$ therefore has an overall minus sign. Eq. (4-25) prints a plus sign. Its final zero remains valid for the metric-compatible case because $B_{af}=B_a{}^c\eta_{cf}$ is skew and its contraction with the symmetric $\eta^{af}$ gives $\operatorname{tr}(B)=0$. The sign can be distinguished on a general test matrix with nonzero trace (L-D19).
