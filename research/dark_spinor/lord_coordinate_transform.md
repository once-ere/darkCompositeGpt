# Lord’s varying frame and coordinate change

## Reference frame change

<!-- CLAIMS: C-001 -->
For four coordinate labels $\mu,\nu,\rho,\alpha,\beta,\gamma,\kappa=0,\dots,3$, let $d_\mu$ be smooth, independent directional derivatives. Their bracket is $[d_\mu,d_\nu]=Y_{\mu\nu}{}^\rho d_\rho$. A local nonsingular array $G^\mu{}_\nu$ transforms the reference vectors as $h'_a{}^\mu=G^\mu{}_\nu h_a{}^\nu$ in Eq. (4-40), where $a$ is a frame label. Write $H^\alpha{}_\mu$ for the inverse array. Then $d'_\mu=H^\alpha{}_\mu d_\alpha$. All repeated labels are summed.

<!-- CLAIMS: C-002 -->
Expand the bracket of the two transformed derivative operators with the product rule. In the terms differentiating $H$, use $d_\alpha H=-H(d_\alpha G)H$. Changing to the new derivative basis gives (L-D37)
$$
Y'_{\mu\nu}{}^\rho
=H^\alpha{}_\mu H^\beta{}_\nu
\left[G^\rho{}_\gamma Y_{\alpha\beta}{}^\gamma
-(d_\alpha G^\rho{}_\beta-d_\beta G^\rho{}_\alpha)\right].
$$
The additional term cancels under the curl condition in (4-41). The two witnesses check a determinant-one shear with vanishing curl and a determinant-one shear with nonzero curl (L-D37).

<!-- CLAIMS: C-003 -->
In a commuting coordinate basis $d_\alpha=\partial/\partial x^\alpha$. Restrict the transformation to a local Jacobian $G^\rho{}_\alpha=\partial y^\rho/\partial x^\alpha$ for new coordinates $y^\rho$ given by a $C^2$ local diffeomorphism. These mixed partials commute. The determinant-one condition in Lord’s $\mathrm{SL}(4,\mathbb R)$ still selects only a subset of the nonsingular Jacobians. A general local affine connection can be transformed using any nonsingular Jacobian. The program checks use the determinant-one example $y^1=x^1+(x^0)^2$ with the other three coordinates fixed (L-D37, L-D38).

## Affine law and torsion

<!-- CLAIMS: C-004 -->
Use the affine connection $\Gamma_{\alpha\beta}{}^\gamma$ with its field slot first, so $D_\beta v^\gamma=\partial_\beta v^\gamma+\Gamma_{\alpha\beta}{}^\gamma v^\alpha$ for an upper vector $v^\alpha$. Require $D'_\nu v'^\rho=H^\beta{}_\nu G^\rho{}_\gamma D_\beta v^\gamma$ with $v'^\rho=G^\rho{}_\gamma v^\gamma$. Differentiating $v'=Gv$ and moving the derivative of $G$ to the other side gives the same law as (4-42) (L-D38).
$$
\Gamma'_{\mu\nu}{}^\rho
=H^\beta{}_\nu\left[
H^\alpha{}_\mu G^\rho{}_\gamma\Gamma_{\alpha\beta}{}^\gamma
+G^\rho{}_\alpha\partial_\beta H^\alpha{}_\mu
\right].
$$
The inhomogeneous term has symmetric lower slots for a coordinate change because $H^\alpha{}_\mu=\partial x^\alpha/\partial y^\mu$. Thus Lord’s torsion $T_{\mu\nu}{}^\rho=\Gamma_{\mu\nu}{}^\rho-\Gamma_{\nu\mu}{}^\rho$ gets only the homogeneous tensor term. The exact shear checks include a nonzero derivative of $H$ and a nonzero old connection (L-D38).
