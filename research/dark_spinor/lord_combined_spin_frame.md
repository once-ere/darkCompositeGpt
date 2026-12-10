# Lord’s combined spin and frame transformation

## Varying Clifford basis and fixed Lorentz rotation

<!-- CLAIMS: C-001 -->
Let $\sigma^a$ denote the upper Weyl block of a local Dirac matrix $\gamma^a$ and let $\bar\sigma^a$ be its lower block. Frame labels $a,b,c,e,f,h$ run from 0 to 3. Let $s(x)\in\mathrm{SL}(2,\mathbb C)$ vary on the local patch and let $S(x)=\operatorname{diag}(s,(s^\dagger)^{-1})$. Starting from constant Weyl matrices $\sigma^a_0$, form $\sigma^a(x)=s(x)\sigma_0^a s(x)^\dagger$. For a fixed proper orthochronous Lorentz rotation $\Lambda^a{}_b$ choose its constant two-spinor representative $\ell_0$ so that $\sigma_0^a=\Lambda^a{}_b\ell_0\sigma_0^b\ell_0^\dagger$. Then $\ell(x)=s(x)\ell_0s(x)^{-1}$ satisfies Eq. (4-8). Its Dirac lift $L$ satisfies $\gamma^a=\Lambda^a{}_b L\gamma^bL^{-1}$ in this moving representation. The checks use a spatial rotation by $\pi$ and a nonconstant $s(x)$, so $d_aL$ is nonzero (L-D44).

## Tensor spinor derivative

<!-- CLAIMS: C-002 -->
Write $R_a{}^b=(\Lambda^{-1})^b{}_a$ and $d'_a=R_a{}^b d_b$. For a rank-two spinor with both spin slots lower, write $\Psi$ for its matrix of components. Apply $\Psi'=L\Psi L^{\mathsf T}$ and $D_a\Psi=d_a\Psi-\mathcal A_a\Psi-\Psi\mathcal A_a^{\mathsf T}$, where $\mathcal A_a$ is the spin connection. Leibniz differentiation gives one derivative of $L$ from each slot. For arbitrary rank the same rule inserts the connection once on each lower spinor slot. In the two-slot check the differentiated transformation gives a nonzero extra term before adding the connections, illustrating the loss of covariance for the bare derivative used in (4-11)–(4-12) (L-D45).

<!-- CLAIMS: C-003 -->
With $K'_a=(d'_aL)L^{-1}$ the corrected connection law is (L-D07, L-D45)
$$
\mathcal A'_a=R_a{}^b L\mathcal A_b L^{-1}+K'_a,\qquad
D'_a\Psi'=R_a{}^b L(D_b\Psi)L^{\mathsf T}.
$$
The inhomogeneous part of (4-14) needs the plus on $(d'_aL)L^{-1}$ for the minus-connection derivative in (4-13). The frame-fixed specialization uses the same sign in (4-31). Equation (4-30) acts by a copy of the spin lift on each spinor slot, by similarity on the gamma matrices, and leaves $\gamma^5=i\gamma^0\gamma^1\gamma^2\gamma^3$ invariant. The rank-two witness checks these specific transformations (L-D07, L-D45, L-D46).

## Auxiliary field and derivative trace

<!-- CLAIMS: C-004 -->
Let $q_{\rm L}$ denote Lord’s nonzero coupling. Define $\gamma_{bc}=[\gamma_b,\gamma_c]/2$ with $[P,Q]=PQ-QP$ and let $\gamma_b=\eta_{ba}\gamma^a$, with diagonal signature $(+---)$. For the fully ordered sum $\mathcal A_a=(q_{\rm L}/2)a_{abc}\gamma^{bc}$ with $a_{abc}=-a_{acb}$ and an ordinary four-component Dirac trace, extract $a_{abc}=-(4q_{\rm L})^{-1}\operatorname{tr}(\gamma_{bc}\mathcal A_a)$. In a constant frame rotation $\gamma'_{bc}=R_b{}^fR_c{}^h L\gamma_{fh}L^{-1}$, so the corrected law for (4-16) is (L-D11, L-D17, L-D47)
$$
a'_{abc}=R_a{}^e R_b{}^f R_c{}^h a_{efh}
-\frac{1}{4q_{\rm L}}\operatorname{tr}(\gamma'_{bc}K'_a).
$$
The third frame matrix supplies the missing free lower slot in the printed homogeneous term.

<!-- CLAIMS: C-005 -->
Define $M_{ba}{}^e=\tfrac14\operatorname{tr}[(d_a\gamma_b)\gamma^e]$. Equations (4-21)–(4-23) follow by applying $d'_a$ to the rotated $\gamma'_b$. The derivative of the spin similarity adds $[K'_a,\gamma'_b]$. Therefore the ordinary-trace shift is $+\tfrac12\operatorname{tr}(K'_a\gamma'_b{}^e)$ with $\gamma'_b{}^e=[\gamma'_b,\gamma'{}^e]/2$. The auxiliary term $2q_{\rm L}a'_{ab}{}^e$, with the last slot raised by $\eta$, has the opposite shift. Their sum $C'_{ba}{}^e=2q_{\rm L}a'_{ab}{}^e+M'_{ba}{}^e$ transforms as a frame tensor. Both shifts and their cancellation were checked for the nonidentity rotation, extending the earlier frame-fixed witness (L-D18, L-D44, L-D47).
