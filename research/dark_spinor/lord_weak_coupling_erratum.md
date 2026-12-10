# Lord’s weak-coupling frame and metric

## Scope and symbols

<!-- CLAIMS: C-001 -->
This note checks the frame path in Eqs. (5-2)–(5-7) of E. A. Lord, *General relativity from gauge invariance* (1971), pp. 438–439. Let $q$ denote Lord’s coupling $g$. Let $h_a{}^\rho$ be his frame and $e_\mu{}^a$ its inverse. Latin indices are frame labels and Greek indices are coordinate labels, each from 0 through 3. Use $\eta=\operatorname{diag}(1,-1,-1,-1)$, $g_{\rho\sigma}=e_\rho{}^a e_\sigma{}^b\eta_{ab}$, and a nonsingular frame near $q=0$. Distinguish the frame profile $b_a{}^\rho$ from the spin auxiliary field $a_{abc}$, which is antisymmetric in its last two slots. Lord prints both quantities with the letter $a$.

## Frame and metric variations

<!-- CLAIMS: C-002 -->
Keep $b_a{}^\rho$ fixed along Lord’s path (5-3), $h_a{}^\rho=\delta_a{}^\rho+q b_a{}^\rho$. Direct differentiation gives $\delta h_a{}^\rho=\delta q\,b_a{}^\rho$. The factor one half in (5-4) does not follow with the same fixed profile. In matrix notation $e=h^{-1}$ gives $\partial_q e=-e b e$. Therefore the exact infinitesimal metric variation on the path is
$$
\delta g_{\rho\sigma}=-\delta q\,(B_{\rho\sigma}+B_{\sigma\rho}),
\qquad B_{\rho\sigma}=e_\rho{}^a b_a{}^\lambda g_{\lambda\sigma}.
$$
The inverse metric used to raise indices is $g^{\rho\sigma}$. Here $B_{\rho\sigma}$ names the frame profile with both labels converted or lowered. The factor one half printed in (5-5) corresponds to varying the frame at half the rate prescribed by (5-3) (L-D33).

<!-- CLAIMS: C-003 -->
Keep the definition $g_{\rho\sigma}=\eta_{\rho\sigma}+q\,A_{\rho\sigma}$ from (5-6). The limit as $q$ tends to zero is $A_{\rho\sigma}\to-(b_{\rho\sigma}+b_{\sigma\rho})$ with $b_{\rho\sigma}=\delta_\rho{}^a b_a{}^\lambda\eta_{\lambda\sigma}$. This follows by taking the derivative at the flat frame, and replaces the half in the paragraph following (5-6) (L-D33).

## Mixed affine connection

<!-- CLAIMS: C-004 -->
Take constant Dirac matrices $\gamma^a$ satisfying $\{\gamma^a,\gamma^b\}=2\eta^{ab}\mathbf 1$, and $\gamma^{bc}=[\gamma^b,\gamma^c]/2$. In Lord’s convention $D_a=d_a-\mathcal A_a$, where $d_a=h_a{}^\mu\partial_\mu$ and $\mathcal A_a=(q/2)a_{abc}\gamma^{bc}$ with the full ordered sum over $b,c$. For $D_a\gamma_b=d_a\gamma_b-[\mathcal A_a,\gamma_b]=C_{ba}{}^c\gamma_c$, the Clifford commutator gives $C_{ba}{}^c=2q\,a_{ab}{}^c$ with $a_{ab}{}^c=a_{abd}\eta^{dc}$. This is the constant-matrix specialization of (4-19) used in (5-2). The printed coefficient of $a_{ab}{}^c$ in (5-2) is $q$ (L-D11, L-D34).

<!-- CLAIMS: C-005 -->
Convert the derivative slot to a coordinate label and impose frame compatibility. The mixed coefficient $\Gamma_{b\mu}{}^\rho$ has its field label $b$ held in the original frame and its derivative label $\mu$ in the coordinate basis. It equals $h_b{}^\sigma\Gamma_{\sigma\mu}{}^\rho$ for the coordinate affine connection $\Gamma_{\sigma\mu}{}^\rho$. Frame compatibility reads $0=\partial_\mu h_b{}^\rho-e_\mu{}^a C_{ba}{}^c h_c{}^\rho+\Gamma_{b\mu}{}^\rho$. Consequently the corrected coefficient entering (5-7) is
$$
\Gamma_{b\mu}{}^\rho
= q\left(2 e_\mu{}^a a_{ab}{}^c h_c{}^\rho-\partial_\mu b_b{}^\rho\right).
$$
The frame derivative receives the full factor and the auxiliary term receives twice the printed coefficient. The mixed connection still tends to zero on this path for bounded smooth profiles (L-D34). The nonlinear field equations beyond this kinematic limit are **NOT COMPUTED** here.
