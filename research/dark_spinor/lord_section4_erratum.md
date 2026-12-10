# Corrected conventions for Lord’s Sections 4 and 5

## Scope and notation

<!-- CLAIMS: C-001 -->
This record gives the checks completed for E. A. Lord, *General relativity from gauge invariance*, Proc. Camb. Philos. Soc. 69, 423–442 (1971), printed pp. 433–439. A correction below is tied to the stated convention and named program check. A full Section 4 audit and the remaining nonlinear Section 5 derivation are **NOT COMPUTED**.

<!-- CLAIMS: C-002 -->
Use $c=\hbar=1$. Latin frame labels $a,b,c,d,e,f$ and Greek coordinate labels $\mu,\nu,\rho,\sigma,\alpha,\beta,\lambda$ run from 0 through 3. Repeated labels are summed over the full range. Use $\eta=\operatorname{diag}(1,-1,-1,-1)$ and Dirac matrices $\gamma^a$ satisfying $\{\gamma^a,\gamma^b\}=2\eta^{ab}\mathbf 1_4$. Define $\gamma^{ab}=[\gamma^a,\gamma^b]/2$ with $[X,Y]=XY-YX$. Indices on the frame matrices are moved with $\eta$. The ordinary matrix trace is $\operatorname{tr}(\gamma_b\gamma^e)=4\delta_b{}^e$ (L-D01, L-D02, L-D10).

## Local transformation, Eqs. (4-14), (4-30) and (4-31)

<!-- CLAIMS: C-003 -->
Use $D_a\psi=d_a\psi-\mathcal A_a\psi$, where $\psi$ is a Dirac spinor, $d_a$ a frame derivative, and $\mathcal A_a$ Lord’s spin connection. Write $s\in\mathrm{SL}(2,\mathbb C)$ for the two-component spin transformation and $S=\operatorname{diag}(s,(s^\dagger)^{-1})$ for its Dirac lift in the chiral basis. For the active law $\psi'=S\psi$ at fixed derivative frame, the product rule gives (L-D06, L-D07, L-S01)
$$
\mathcal A'_a=S\mathcal A_a S^{-1}+K_a,\qquad
K_a=(d_aS)S^{-1}=-S(d_aS^{-1}).
$$
The $+S(d_aS^{-1})$ printed for the connection leaves $2(d_aS)\psi$. The displayed corrected law makes $D'_a\psi'=SD_a\psi$ in the checked frame-fixed case (L-D06, L-D07).

## Auxiliary and Clifford coefficients, Eqs. (4-15)–(4-25) and (4-32)

<!-- CLAIMS: C-004 -->
Use $q$ for Lord’s coupling $g$ and $a_{abc}=-a_{acb}$ for his auxiliary coefficient. Equation (4-15) uses $\mathcal A_a=(q/2)a_{abc}\gamma^{bc}$ in the full ordered convention. For $q\ne0$, the reconstruction and the frame coefficient obtained from $d_a\gamma_b-[\mathcal A_a,\gamma_b]=C_{ba}{}^e\gamma_e$ are (L-D10, L-D11, L-D12)
$$
a_{abc}=-\frac{\operatorname{tr}(\gamma_{bc}\mathcal A_a)}{4q},
\qquad
C_{ba}{}^e=2q a_{ab}{}^e+\tfrac14\operatorname{tr}[(d_a\gamma_b)\gamma^e],
\qquad a_{ab}{}^e=a_{abd}\eta^{de}.
$$
Thus (4-20) needs the full-sum factor $2q$ on the auxiliary term and one quarter on the ordinary trace. The same $2q$ applies for constant gamma matrices in (5-2) (L-D11, L-D12, L-D34).

<!-- CLAIMS: C-005 -->
The frame-fixed (4-32) is $a'_{abc}=a_{abc}-\operatorname{tr}(\gamma'_{bc}K_a)/(4q)$, with $\gamma'_b=S\gamma_b S^{-1}$. The derivative trace in (4-21) and (4-23) shifts by $+\tfrac12\operatorname{tr}(K_a\gamma'_b{}^e)$ where $\gamma'_b{}^e=[\gamma'_b,\gamma'{}^e]/2$. This cancels the shift of $2q a'_{ab}{}^e$. (L-D17, L-D18).

<!-- CLAIMS: C-012 -->
Equation (4-16) also leaves one auxiliary index unpaired in the printed homogeneous term.

<!-- CLAIMS: C-013 -->
The auxiliary calculation here holds the derivative frame fixed. The full combined Lorentz frame change is **NOT COMPUTED**.

<!-- CLAIMS: C-006 -->
For the volume components $\epsilon_{abcd}$ normalized by $\epsilon_{0123}=1$, define $B_a{}^f=C_{ae}{}^f$ for a fixed derivative slot $e$. Each lower slot in $D_e\epsilon_{abcd}$ subtracts its connection term. The four insertions sum to $-\operatorname{tr}(B)\epsilon_{abcd}$. For a metric-compatible $B$, this trace is zero. The minus sign is needed in the intermediate line of (4-25) (L-D19).

## Reference frame corrections, Eqs. (4-37) and (4-38)

<!-- CLAIMS: C-007 -->
Let $h_a{}^\rho$ convert to an upper coordinate component, $v^\rho=h_b{}^\rho v^b$, and let $e_\rho{}^a$ be the inverse. Let $\Gamma^\rho{}_{\mu a}$ be the affine connection with upper output $\rho$, field slot $\mu$ and derivative slot $a$. The frame-compatibility equation differentiates $h_b{}^\rho$, and the upper-vector law has the free index $\rho$ on both sides (L-D14, L-D15).
$$
\begin{aligned}
0&=d_a h_b{}^\rho-C_{ba}{}^c h_c{}^\rho+\Gamma^\rho{}_{\mu a}h_b{}^\mu,\\
D_a v^\rho &= d_a v^\rho+\Gamma^\rho{}_{\mu a}v^\mu.
\end{aligned}
$$
The printed derivative in (4-37) uses $h_a{}^\rho$. The printed left side of (4-38) instead uses $v^\mu$ (L-D14, L-D15).

## Spin curvature and cyclic curvature, Eqs. (4-47), (4-48), and (4-51)

<!-- CLAIMS: C-008 -->
In coordinates write $\Gamma^\rho{}_{\mu\nu}$ for the affine connection with field slot $\mu$ and derivative slot $\nu$. Lord’s torsion is $T_{\mu\nu}{}^\sigma=\Gamma^\sigma{}_{\mu\nu}-\Gamma^\sigma{}_{\nu\mu}$. In this section the brackets alternate the two tensorial second derivatives. For a spinor, $D_\mu D_\nu\psi=(\partial_\mu-\mathcal A_\mu)(D_\nu\psi)-\Gamma^\sigma{}_{\nu\mu}D_\sigma\psi$. For a covector also differentiate the original lower slot with the usual minus connection. Define $R_{\mu\nu\rho}{}^\sigma$ as the curvature acting on the covector slot in $[D_\mu,D_\nu]v_\rho=R_{\mu\nu\rho}{}^\sigma v_\sigma+T_{\mu\nu}{}^\sigma D_\sigma v_\rho$. The coordinate spin curvature is $\mathcal F_{\mu\nu}=\partial_\nu\mathcal A_\mu-\partial_\mu\mathcal A_\nu+[\mathcal A_\mu,\mathcal A_\nu]$. Use $R_{\mu\nu\alpha\beta}=g_{\beta\sigma}R_{\mu\nu\alpha}{}^\sigma$ for the covariant metric $g$, and use curved Clifford matrices formed by $\gamma^\mu=h_a{}^\mu\gamma^a$. In a Clifford-compatible bivector connection the spinor equations become (L-D29, L-D30, L-D31, L-D32)
$$
\mathcal F_{\mu\nu}=\tfrac14 R_{\mu\nu\alpha\beta}\gamma^{\alpha\beta},\qquad
[D_\mu,D_\nu]\psi=\mathcal F_{\mu\nu}\psi+T_{\mu\nu}{}^\sigma D_\sigma\psi .
$$
For the full sum the printed one half doubles the spin curvature. A sum over only $\alpha<\beta$ uses one half (L-D31).

<!-- CLAIMS: C-009 -->
With $\sum_{\rm cyc}$ summing the three cyclic permutations of $(\lambda,\mu,\nu)$, the differential identity (4-50) has the printed sign. The algebraic identity (4-51) needs the opposite overall sign on its right side (L-D35, L-D36).
$$
\begin{aligned}
\sum_{\rm cyc}D_\lambda R_{\mu\nu\rho}{}^\sigma
&=-\sum_{\rm cyc}T_{\lambda\mu}{}^\alpha R_{\nu\alpha\rho}{}^\sigma,\\
\sum_{\rm cyc}R_{\lambda\mu\nu}{}^\sigma
&=\sum_{\rm cyc}\left(D_\lambda T_{\mu\nu}{}^\sigma
 +T_{\lambda\mu}{}^\alpha T_{\nu\alpha}{}^\sigma\right).
\end{aligned}
$$

## Weak-coupling path, Eqs. (5-3) to (5-7)

<!-- CLAIMS: C-010 -->
Keep $b_a{}^\rho$ fixed in $h_a{}^\rho=\delta_a{}^\rho+q b_a{}^\rho$. This profile uses a different symbol from $a_{abc}$. Use the special frame with constant $\gamma^a$ and set $d_a=h_a{}^\mu\partial_\mu$. Writing $g=e\eta e^{\mathsf T}$ and $P_{\rho\sigma}=e_\rho{}^a b_a{}^\lambda g_{\lambda\sigma}$, the precise variations and mixed connection are (L-D33, L-D34)
$$
\begin{aligned}
\delta h_a{}^\rho&=\delta q\,b_a{}^\rho,\qquad
\delta g_{\rho\sigma}=-\delta q\,(P_{\rho\sigma}+P_{\sigma\rho}),\\
h_b{}^\sigma\Gamma^\rho{}_{\sigma\mu}
&=q\left(2e_\mu{}^a a_{ab}{}^c h_c{}^\rho-\partial_\mu b_b{}^\rho\right).
\end{aligned}
$$
The halves printed for frame and metric variation in (5-4) and (5-5) do not follow from the fixed profile in (5-3). If $g_{\rho\sigma}=\eta_{\rho\sigma}+q A_{\rho\sigma}$ as in (5-6), then $A_{\rho\sigma}$ tends to $-(P_{\rho\sigma}+P_{\sigma\rho})$ evaluated at $q=0$. The mixed formula corrects the factors in (5-7). These changes apply to the stipulated weak-coupling path before field equations are imposed (L-D33, L-D34).

## Wording for the project instructions

<!-- CLAIMS: C-011 -->
Require a stated active spin representation, derivative sign, trace and bivector normalization, and full or restricted summation before using Lord’s formulas. Use the frame-fixed gauge law, auxiliary split, frame index corrections, spin curvature and cyclic identities, and weak-coupling variations written above. Preserve the distinction between $q$, the Lorentz-sector auxiliary coupling, and $g_d$, the internal dark-gauge coupling. Keep formula-level checks and checked specializations visible. An unchecked generalization remains **NOT COMPUTED**.
