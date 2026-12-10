# Dark Dirac operator on two curved backgrounds

## Conventions and coupling

<!-- CLAIMS: C-001 -->
Take metric signature $(+---)$ and zero torsion. Let $e^a{}_\mu$ be an orthonormal coframe, which expresses local Minkowski axes in coordinate components, and let $e_a{}^\mu$ be its inverse. Greek indices label coordinates and Latin $a,b$ label local axes. The constant local matrices obey $\{\gamma^a,\gamma^b\}=2\eta^{ab}I_4$. Set $\gamma^\mu=e_a{}^\mu\gamma^a$, $\gamma^{ab}=[\gamma^a,\gamma^b]/2$, and $\gamma^{\mu\nu}=[\gamma^\mu,\gamma^\nu]/2$. The local spin connection in the plus-connection convention is $\Omega_\mu=\omega_{\mu ab}\gamma^{ab}/4$, where the vector connection $\omega_{\mu ab}$ is antisymmetric in $a,b$. This is the torsion-free convention used below (L-D01, L-D10, L-D20).

<!-- CLAIMS: C-002 -->
The internal gauge field is the matrix $A_\mu=A_\mu^I T_I$ in the compact adjoint, with Hermitian generators $T_I$ and coupling $g_d$. The spin and internal actions commute by construction. The dark-spinor derivative is
$$
\mathscr D_\mu=\partial_\mu+\Omega_\mu-i g_d A_\mu .
$$
For $\Psi'=SU\Psi$, a point-dependent Lorentz spin transformation $S$ and an internal transformation $U$, product differentiation gives $\Omega'_\mu=S\Omega_\mu S^{-1}-(\partial_\mu S)S^{-1}$ and $A'_\mu=UA_\mu U^{-1}-i(\partial_\mu U)U^{-1}/g_d$. It follows that $\mathscr D'_\mu\Psi'=SU\mathscr D_\mu\Psi$. In a common spin basis Lord’s connection is $\mathcal A_\mu=-\Omega_\mu$. For $\mathcal A_\mu$ in Lord’s original block order and the dark field in the M31 block order, use $\Omega_\mu=-P\mathcal A_\mu P$ with the constant Weyl block exchange $P=\gamma^0$ (L-D07, L-S08).

## Squaring the operator

<!-- CLAIMS: C-003 -->
Use the curvature convention $[\nabla_\mu,\nabla_\nu]v^\rho=R^\rho{}_{\sigma\mu\nu}v^\sigma$ on an upper vector, with Ricci tensor $R_{\sigma\nu}=R^\rho{}_{\sigma\rho\nu}$ and scalar $R=g^{\sigma\nu}R_{\sigma\nu}$. The metric connection is denoted $\Gamma^\lambda{}_{\mu\nu}$. Its curvature in the local axes is $R_{ab\mu\nu}=e_a{}^\rho e_b{}^\sigma g_{\rho\lambda}R^\lambda{}_{\sigma\mu\nu}$. For the internal field set $F_{\mu\nu}=\partial_\mu A_\nu-\partial_\nu A_\mu-i g_d[A_\mu,A_\nu]$. In these conventions the spin and internal curvatures contribute
$$
[\mathscr D_\mu,\mathscr D_\nu]
=\tfrac14 R_{ab\mu\nu}\gamma^{ab}-i g_d F_{\mu\nu}.
$$
The spin coefficient follows from the bivector realization of the local Lorentz algebra. The gauge coefficient follows by expanding the two products of $\partial-i g_d A$ (L-D10, L-D23).

<!-- CLAIMS: C-004 -->
The compatibility identity is $\partial_\mu\gamma^\nu+[\Omega_\mu,\gamma^\nu]=-\Gamma^\nu{}_{\mu\lambda}\gamma^\lambda$. Use it to move the second gamma through the first derivative in $\slashed{\mathscr D}^2$, where $\slashed{\mathscr D}=\gamma^\mu\mathscr D_\mu$. The symmetric gamma product gives the bundle Laplacian
$$
\Box_{\mathscr D}=g^{\mu\nu}
  (\mathscr D_\mu\mathscr D_\nu-\Gamma^\lambda{}_{\mu\nu}\mathscr D_\lambda).
$$
The antisymmetric product gives $\tfrac12\gamma^{\mu\nu}[\mathscr D_\mu,\mathscr D_\nu]$. The four-gamma term in the gravitational contraction vanishes by the first Bianchi identity, and the two-gamma term vanishes by the symmetry of the Ricci tensor. Its scalar part is $-R/4$. The full result in the stated conventions is (L-D22, L-D23)
$$
\slashed{\mathscr D}^{\,2}=
\Box_{\mathscr D}-\frac{R}{4}
-\frac{i g_d}{2}\gamma^{\mu\nu} F_{\mu\nu}.
$$
The exact curvature test starts from symmetric bilinear forms on the six independent antisymmetric index pairs and projects out the completely antisymmetric part. It verifies the contraction on every projected basis generator (L-D22).

## FLRW example

<!-- CLAIMS: C-005 -->
Let $t$ be cosmic time, $\mathbf x$ the coordinates of flat spatial slices, and $a(t)>0$ their scale factor. Use $ds^2=dt^2-a(t)^2d\mathbf x^2$ with coframe $(dt,a\,dx^1,a\,dx^2,a\,dx^3)$. Let $H=\dot a/a$. The tetrad compatibility equation gives $\omega_{j0i}=\dot a\,\delta_{ji}$. The connection term in $\slashed{\mathscr D}$ follows because each spatial direction contributes $\dot a\,\gamma^0/(2a)$. With zero background dark gauge field the operator is (L-D20)
$$
\slashed{\mathscr D}=
\gamma^0(\partial_t+3H/2)+a^{-1}\sum_{i=1}^3\gamma^i\partial_i .
$$

## Exterior Schwarzschild example

<!-- CLAIMS: C-006 -->
Use $f(r)=1-2M/r$ with $M$ in length units, $r>2M$, and $0<\theta<\pi$. The metric has line element $f\,dt^2-f^{-1}dr^2-r^2d\theta^2-r^2\sin^2\theta\,d\phi^2$, with coframe $(\sqrt f\,dt,dr/\sqrt f,r\,d\theta,r\sin\theta\,d\phi)$. The same compatibility equation gives the connection part $\sqrt f(1/r+f'/(4f))\gamma^1+(\cot\theta)/(2r)\gamma^2$. With zero background dark gauge field this yields (L-D21)
$$
\begin{aligned}
\slashed{\mathscr D}={}&
  f^{-1/2}\gamma^0\partial_t
  +\sqrt f\,\gamma^1(\partial_r+1/r+f'/(4f))\\
 &+r^{-1}\gamma^2(\partial_\theta+\tfrac12\cot\theta)
  +(r\sin\theta)^{-1}\gamma^3\partial_\phi .
\end{aligned}
$$
These are prescribed spacetimes. A dynamical solution sourced by the dark field, a gravitational pairing interaction, and propagating torsion are **NOT COMPUTED** here.
