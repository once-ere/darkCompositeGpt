# Lord’s weak spin-two potential and Eq. (5-16)

## Torsion-free rescaled connection

<!-- CLAIMS: C-001 -->
Let $\mu,\nu,\rho,\sigma,\lambda,a$ run from 0 through 3, summing repeated upper and lower labels. Use $\eta=\operatorname{diag}(1,-1,-1,-1)$. Let $q$ denote Lord’s constant coupling $g$, reserving $g_{\mu\nu}$ for the metric and $g^{\mu\nu}$ for its inverse. Write $g_{\mu\nu}=\eta_{\mu\nu}+qH_{\mu\nu}$ as in (5-6), with $H$ held finite as $q\to0$. Write $\Gamma^\rho{}_{\mu\nu}$ with field slot $\mu$ and derivative slot $\nu$. For zero torsion and metric compatibility, let $\Gamma_{\mu\nu\rho}=g_{\rho\sigma}\Gamma^\sigma{}_{\mu\nu}=qB_{\mu\nu\rho}$. Since $\partial_\mu g_{\nu\rho}=q\partial_\mu H_{\nu\rho}$, the metric-compatibility equation gives (5-11)–(5-12) directly (L-D57)
$$
B_{\mu\nu\rho}=\tfrac12(\partial_\nu H_{\rho\mu}+\partial_\mu H_{\nu\rho}-\partial_\rho H_{\mu\nu}).
$$
Here $\partial_\mu$ denotes the coordinate derivative.

<!-- CLAIMS: C-002 -->
Let $R_{\mu\nu\rho}{}^\sigma$ be the coefficient of $v_\sigma$ in the commutator $[\nabla_\mu,\nabla_\nu]v_\rho$ on a covector $v$ for the stated metric connection. With $B_{\mu\nu}{}^\sigma=g^{\sigma\lambda}B_{\mu\nu\lambda}$, the rescaled curvature $2R/q$ for $q\ne0$ obeys (5-13)–(5-14) (L-D57)
$$
\frac{2}{q}R_{\mu\nu\rho}{}^\sigma
=2(\partial_\nu B_{\rho\mu}{}^\sigma-\partial_\mu B_{\rho\nu}{}^\sigma)
 +2q(B_{\rho\mu}{}^\lambda B_{\lambda\nu}{}^\sigma-B_{\rho\nu}{}^\lambda B_{\lambda\mu}{}^\sigma).
$$
The derivative acts on the inverse metric in each raised $B$. The finite witness has a nonzero quadratic term.

## Correction with the ordered bivector normalization

<!-- CLAIMS: C-003 -->
Use the fixed frame profile $h_a{}^\rho=\delta_a{}^\rho+qb_a{}^\rho$, where $\delta_a{}^\rho$ is the identity at $q=0$. Use the full ordered bivector expansion $\mathcal A_a=(q/2)a_{abc}\gamma^{bc}$ for the spin connection, with $\gamma^{bc}=[\gamma^b,\gamma^c]/2$, $\{\gamma^b,\gamma^c\}=2\eta^{bc}\mathbf1_4$ for the constant Dirac matrices, and $a_{abc}=-a_{acb}$. In this paragraph $b,c$ as indices are frame labels from 0 to 3. At $q=0$ identify frame labels with coordinate labels and lower the profile with $\eta$, so $b_{\mu\nu}=\eta_{\nu\rho}b_\mu{}^\rho$. The metric slope is $H_{\mu\nu}\to-(b_{\mu\nu}+b_{\nu\mu})$. Let $e_\mu{}^a$ be the inverse frame, $\mathcal A_\nu=e_\nu{}^a\mathcal A_a$, and $\gamma^\rho=h_b{}^\rho\gamma^b$. Lord’s minus-connection derivative gives the curved Clifford compatibility identity
$$
\partial_\nu\gamma^\rho+\Gamma^\rho{}_{\mu\nu}\gamma^\mu-[\mathcal A_\nu,\gamma^\rho]=0.
$$
The commutator contributes $[\mathcal A_\nu,\gamma^\rho]=2q a_{\nu b c}\eta^{c\rho}\gamma^b$ at leading order. Together with $\partial_\nu\gamma^\rho=q(\partial_\nu b_b{}^\rho)\gamma^b$, the compatibility equation gives the limiting $B_{\mu\nu\rho}=2a_{\nu\mu\rho}-\partial_\nu b_{\mu\rho}$ (L-D33, L-D34).

<!-- CLAIMS: C-004 -->
For the weak-limit tensors, write the potential of (5-15) as $\mathcal P_{\nu\mu\rho}=\partial_\rho H_{\mu\nu}-\partial_\mu H_{\rho\nu}$ and set $C_{\mu\rho}=(b_{\rho\mu}-b_{\mu\rho})/2$. From (5-12), $\mathcal P_{\nu\mu\rho}=B_{\rho\nu\mu}-B_{\mu\nu\rho}$. Taking this difference of the two limiting connection components and using $a_{\nu\rho\mu}=-a_{\nu\mu\rho}$ gives (L-D58)
$$
\mathcal P_{\nu\mu\rho}=-4a_{\nu\mu\rho}-2\partial_\nu C_{\mu\rho}.
$$
The printed $2a_{\nu\mu\rho}+\partial_\nu C_{\mu\rho}$ is $-\mathcal P_{\nu\mu\rho}/2$ in these conventions. The gradient shift still drops out of the derivative curl in the first pair of the four-slot linear curvature, since coordinate partial derivatives commute. This establishes the correction with the fixed profile, lower-slot order and bivector convention stated above.
