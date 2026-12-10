# Classical gravitational sources for the dark sector

## Conventions

<!-- CLAIMS: C-001 -->
Use signature $(+---)$, a torsion-free metric connection, and curvature defined by $[\nabla_\mu,\nabla_\nu]v^\rho=R^\rho{}_{\sigma\mu\nu}v^\sigma$. Contract $R_{\sigma\nu}=R^\rho{}_{\sigma\rho\nu}$, $R=g^{\mu\nu}R_{\mu\nu}$, and $G_{\mu\nu}=R_{\mu\nu}-g_{\mu\nu}R/2$. Use $\gamma^\mu=e_a{}^\mu\gamma^a$, with inverse orthonormal tetrad $e_a{}^\mu$, Clifford matrices obeying $\{\gamma^a,\gamma^b\}=2\eta^{ab}I_4$, and derivative $\mathscr D_\mu=\partial_\mu+\Omega_\mu-i g_d A_\mu$. Here $\Omega_\mu$ is the Lorentz spin connection and $A_\mu$ the independent internal gauge connection. The classical spinor can be represented by Grassmann variables for the variational calculation.

## Spinor field equation and Hilbert tensor

<!-- CLAIMS: C-002 -->
Let $V$ be a real local spin and gauge scalar formed from the spinor and flat-frame contractions, with no explicit metric in those contractions. Define $\bar\Psi=\Psi^\dagger\gamma^0$ in the local frame. The spinor action is $\int d^4x\,\sqrt{-g}\,\mathcal L_\Psi$, with
$$
\mathcal L_\Psi=\frac i2\bar\Psi\gamma^\mu
       \overleftrightarrow{\mathscr D}_\mu\Psi-V.
$$
The arrow expression means $\bar\Psi\gamma^\mu\mathscr D_\mu\Psi-(\mathscr D_\mu\bar\Psi)\gamma^\mu\Psi$. The derivative on the adjoint row has the opposite connection on that row. Integrating the derivative of the varied adjoint by parts and using tetrad compatibility gives
$$
i\gamma^\mu\mathscr D_\mu\Psi-\partial_{\bar\Psi}V=0.
$$
For the Grassmann variation, the coefficient $\partial_{\bar\Psi}V$ is defined with $\delta\bar\Psi$ placed on its left.

<!-- CLAIMS: C-003 -->
In the symmetric tetrad variation, $\delta\gamma^\mu=\delta g^{\mu\nu}\gamma_\nu/2$. Variation of the connection in the Hermitian kinetic term contracts $\delta\omega_{\mu ab}$ with the completely antisymmetric three-gamma tensor. At a point in an orthonormal frame, write $s_{ab}=\delta g_{ab}/2$ for a symmetric covariant metric perturbation. The derivative contribution is $\delta\omega_{cab}=\nabla_b s_{ac}-\nabla_a s_{bc}$. Each term has zero antisymmetric projection on $c,a,b$ because $s_{ac}=s_{ca}$, and the explicit spinor insertion cancels (L-D27 in two languages).

<!-- CLAIMS: C-004 -->
Use $T_{\mu\nu}=2(\sqrt{-g})^{-1}\delta S_{\rm matter}/\delta g^{\mu\nu}$. In this variation hold the spinors and internal connection fixed as independent fields. Varying the inverse tetrad in the kinetic contraction gives the two symmetrized terms, and varying $\sqrt{-g}$ gives the last term. The resulting spinor tensor is
$$
T^{(\Psi)}_{\mu\nu}=\frac i4
\left(\bar\Psi\gamma_\mu\overleftrightarrow{\mathscr D}_\nu\Psi
     +\bar\Psi\gamma_\nu\overleftrightarrow{\mathscr D}_\mu\Psi\right)
-g_{\mu\nu}\mathcal L_\Psi .
$$
The local potential is included through $\mathcal L_\Psi$. A renormalized quantum expectation of this tensor is **NOT COMPUTED**. The cancellation of the connection variation needed in the formula is L-D27.

## Assumed canonical condensate source

<!-- CLAIMS: C-005 -->
Let $\Delta$ be a model complex scalar for the composite channel and $U(\Delta,\Delta^*)$ its assumed real effective potential. Take $\mathcal L_\Delta=g^{\mu\nu}\partial_\mu\Delta^*\partial_\nu\Delta-U$. Varying the symmetric inverse metric in the kinetic term and the volume factor gives (L-D28)
$$
T^{(\Delta)}_{\mu\nu}
=\partial_\mu\Delta^*\partial_\nu\Delta+\partial_\nu\Delta^*\partial_\mu\Delta
-g_{\mu\nu}\mathcal L_\Delta .
$$
The two stress tensors refer to the microscopic and effective descriptions, respectively. Adding the complete microscopic source and a condensate source for those same degrees of freedom would require a matching prescription. Its computation is outside this result.

## Einstein and homogeneous field equations

<!-- CLAIMS: C-006 -->
With action $S_{\rm grav}=-(16\pi G_N)^{-1}\int d^4x\,\sqrt{-g}\,R$ in this curvature and stress convention, the metric equation is $G_{\mu\nu}=8\pi G_N T_{\mu\nu}$. Here $G_N$ is Newton's constant and $T_{\mu\nu}$ is the source in the selected description. In the spatially flat geometry $ds^2=dt^2-a(t)^2d\mathbf x^2$, define $H=\dot a/a$. Equation L-D24 verifies $G_{00}=3H^2$ and $G_{ij}=-(2a\ddot a+\dot a^2)\delta_{ij}$. For a homogeneous and isotropic total source with density $\rho$ and pressure $p$, these give
$$
3H^2=8\pi G_N\rho,\qquad
2\dot H+3H^2=-8\pi G_N p.
$$

<!-- CLAIMS: C-007 -->
For a homogeneous canonical $\Delta(t)$ the field equation and stress components are (L-D26, L-D28)
$$
\begin{aligned}
0&=\ddot\Delta+3H\dot\Delta+\partial_{\Delta^*}U,\\
\rho_\Delta&=|\dot\Delta|^2+U,\qquad p_\Delta=|\dot\Delta|^2-U.
\end{aligned}
$$
Write $\Delta=q+iw$ with real $q,w$ so that $\partial_{\Delta^*}=(\partial_q+i\partial_w)/2$. Direct differentiation gives $\dot\rho_\Delta+3H(\rho_\Delta+p_\Delta)=2\operatorname{Re}(\dot\Delta^*(\ddot\Delta+3H\dot\Delta+\partial_{\Delta^*}U))$. Both programs check that identity (L-D26). A time-independent stationary field with positive $U$ therefore has $p_\Delta=-\rho_\Delta$ in this assumed description. Neither the normalization of $U$ nor the physical phase or cosmological history has been calculated.

## Static check

<!-- CLAIMS: C-008 -->
For $f=1-2M/r$ and $r>2M$, the diagonal Schwarzschild metric with entries $(f,-1/f,-r^2,-r^2\sin^2\theta)$ has zero Einstein tensor in the specified convention (L-D25 in two languages). It is a vacuum example, which may be used as an exterior background for a test spinor. A self-gravitating static solution of the coupled dark-spinor equations remains **NOT COMPUTED**.
