# Lord’s covector and spinor curvature

## Conventions and torsion

<!-- CLAIMS: C-001 -->
For spacetime labels $\mu,\nu,\rho,\sigma,\alpha,\beta,\lambda$ from 0 through 3, work in a coordinate basis with commuting partial derivatives $\partial_\mu$. Write $\Gamma_{\rho\mu}{}^\sigma$ for the affine connection with the differentiated field slot first. For a covector $v_\rho$ use $D_\mu v_\rho=\partial_\mu v_\rho-\Gamma_{\rho\mu}{}^\sigma v_\sigma$. Indices are moved with the metric $g_{\mu\nu}$ and its inverse $g^{\mu\nu}$. All repeated labels run over the full range. This note uses these conventions when comparing with (4-43)–(4-48).

<!-- CLAIMS: C-002 -->
Set $T_{\mu\nu}{}^\sigma=\Gamma_{\mu\nu}{}^\sigma-\Gamma_{\nu\mu}{}^\sigma$, with the last index lowered by $g_{\sigma\rho}$. From $D_\mu g_{\rho\sigma}=0$, add $\partial_\nu g_{\mu\sigma}$ and $\partial_\mu g_{\nu\sigma}$ and subtract $\partial_\sigma g_{\mu\nu}$. Rearranging the resulting connection terms gives the symmetric part
$$
\Gamma_{(\mu\nu)}{}^\rho =
\tfrac12 g^{\rho\sigma}\big(\partial_\nu g_{\mu\sigma}
 +\partial_\mu g_{\nu\sigma}-\partial_\sigma g_{\mu\nu}
 +T_{\nu\sigma\mu}+T_{\mu\sigma\nu}\big).
$$
Parentheses on the two labels denote the average of the two orders. The antisymmetric part is $T_{\mu\nu}{}^\rho/2$. The torsionful metric split and the chosen sign agree with Lord (4-43) and (4-44) (L-D29). Tensoriality under coordinate change needs its own check.

## Covector commutator

<!-- CLAIMS: C-003 -->
On a first derivative $w_{\rho\nu}=D_\nu v_\rho$, the second derivative is $\partial_\mu w_{\rho\nu}-\Gamma_{\rho\mu}{}^\lambda w_{\lambda\nu}-\Gamma_{\nu\mu}{}^\lambda w_{\rho\lambda}$. Antisymmetrizing with the order $\mu,\nu$ fixed gives
$$
[D_\mu,D_\nu]v_\rho=R_{\mu\nu\rho}{}^\sigma v_\sigma
 +T_{\mu\nu}{}^\sigma D_\sigma v_\rho ,
$$
where the curvature coefficient is
$$
R_{\mu\nu\rho}{}^\sigma
=\partial_\nu\Gamma_{\rho\mu}{}^\sigma
 -\partial_\mu\Gamma_{\rho\nu}{}^\sigma
 +\Gamma_{\rho\mu}{}^\lambda\Gamma_{\lambda\nu}{}^\sigma
 -\Gamma_{\rho\nu}{}^\lambda\Gamma_{\lambda\mu}{}^\sigma .
$$
The last term of the second derivative accounts for $T_{\mu\nu}{}^\sigma D_\sigma v_\rho$. Both torsion and curvature terms contribute in the exact witnesses for (4-45) and (4-46) (L-D30).

## Spinor commutator and corrected normalization

<!-- CLAIMS: C-004 -->
Let $\psi$ be a four-component spinor and $\mathcal A_\mu$ its spin connection. Use $D_\mu\psi=(\partial_\mu-\mathcal A_\mu)\psi$. Let $\gamma^\alpha$ be Dirac matrices with $\{\gamma^\alpha,\gamma^\beta\}=2g^{\alpha\beta}\mathbf 1$, $\gamma_\alpha=g_{\alpha\beta}\gamma^\beta$, and $\gamma^{\alpha\beta}=[\gamma^\alpha,\gamma^\beta]/2$. For endomorphisms the spin connection acts as $-[\mathcal A_\mu,\cdot]$. A compatible connection makes $D_\mu\gamma_\rho=0$, with both the endomorphism and lower covector slot differentiated (L-D31).

<!-- CLAIMS: C-005 -->
Apply the commutator to the compatible $\gamma_\rho$. The spin curvature $\mathcal F_{\mu\nu}=\partial_\nu\mathcal A_\mu-\partial_\mu\mathcal A_\nu+[\mathcal A_\mu,\mathcal A_\nu]$ then satisfies $[\mathcal F_{\mu\nu},\gamma_\rho]+R_{\mu\nu\rho}{}^\sigma\gamma_\sigma=0$. Lower the last curvature label as $R_{\mu\nu\alpha\beta}=g_{\beta\sigma}R_{\mu\nu\alpha}{}^\sigma$. Since $Dg=0$, the commutator acting on the two metric slots gives $R_{\mu\nu\alpha\beta}+R_{\mu\nu\beta\alpha}=0$. The ordinary Clifford commutator $[\gamma^{\alpha\beta},\gamma_\rho]=2(\delta^\beta_\rho\gamma^\alpha-\delta^\alpha_\rho\gamma^\beta)$ means that the full contraction of $R_{\mu\nu\alpha\beta}\gamma^{\alpha\beta}$ with $\gamma_\rho$ in the commutator gives $-4R_{\mu\nu\rho}{}^\sigma\gamma_\sigma$. For a bivector spin connection the resulting coefficient is one quarter (L-D10, L-D31).
$$
\mathcal F_{\mu\nu}=\tfrac14 R_{\mu\nu\alpha\beta}\gamma^{\alpha\beta}.
$$

<!-- CLAIMS: C-006 -->
The half printed in (4-48) gives twice the spin curvature with the stated full ordered sum and bivector definition. With one summand for each $\alpha<\beta$ the coefficient is one half. In (4-47) use the same corrected curvature and the torsion term from the derivative slot (L-D31, L-D32).
$$
[D_\mu,D_\nu]\psi =
\tfrac14 R_{\mu\nu\alpha\beta}\gamma^{\alpha\beta}\psi
 +T_{\mu\nu}{}^\sigma D_\sigma\psi .
$$
