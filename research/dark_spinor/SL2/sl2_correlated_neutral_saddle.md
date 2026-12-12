# A neutral homogeneous gap in the determinant-coupled SL2 measure

## Neutral pair variable and exact determinant

<!-- CLAIMS: C-001 -->
On the unit four-torus, let the coframe $E$ and the four traceless complex spin-connection matrices $A_\mu$ be distributed by the positive correlated geometry law. In the chosen gauge $E=\left(\begin{smallmatrix}e^l&u^\mathsf T T\\0&T\end{smallmatrix}\right)$, where $u=z/\sqrt{1+|z|^2}$, and $T$ is upper triangular with positive diagonal. The real coordinates of $l,z,T$ (using log diagonals) and of $A_\mu$ have independent Gaussian Fourier amplitudes of variance $(1+4\pi^2|k|^2)^{-8}$ at $k\in\mathbb Z^4$. Expectation under that reference is $\mathbb E_0$. The positive geometry weight $W_{\rm geom}=\exp[-\lambda V-\kappa\mathcal I]$ uses $\lambda,\kappa\ge0$, volume $V=\int\det E\,d^4x>0$, and the positive integral $\mathcal I$ of the squared curvature expressed in the coframe. A complex phase is not included in the minimization below (DS-G99a, DS-G99f, DS-G99g).

<!-- CLAIMS: C-002 -->
Let $\gamma^a$ be Hermitian Euclidean Dirac matrices and use their Hermitian chirality matrix $\gamma_5=\gamma^0\gamma^1\gamma^2\gamma^3$, of square one. In the chiral frame put $B_\mu=\sum_a\gamma^a(E^{-1})^\mu{}_a$, $\Omega_\mu=\operatorname{diag}(A_\mu,-A_\mu^\dagger)$, and
$$
K_J=-i\sum_\mu\left[B_\mu\partial_\mu+\tfrac12\partial_\mu B_\mu+
\tfrac12(B_\mu\Omega_\mu-\Omega_\mu^\dagger B_\mu)\right]+\sum_\mu B_\mu J_\mu
$$
for a real periodic vector source $J$. This is self adjoint on the first Sobolev space of the periodic spinor. The matrix $\gamma_5$ anticommutes with $B_\mu$ and commutes with $\Omega_\mu$, so $\gamma_5$ anticommutes with $K_J$ (DS-G99d, DS-G99g).

<!-- CLAIMS: C-003 -->
For a real constant neutral pseudoscalar auxiliary field $\Delta$, add $i\Delta\gamma_5$ to the Euclidean spinor inverse $m+iK_J$, with $m>0$ kept fixed. Since the scalar $\Delta$ is constant, the squared self-adjoint operator is $(K_J+\Delta\gamma_5)^2=K_J^2+\Delta^2 I$. This insertion is neutral under the Abelian phase of the spinor. Put $x=\Delta^2$ and choose the homogeneous cost $x V/(4G)$ at attractive strength $G>0$. For $n_f\ge1$ flavors and fixed Pauli–Villars scale $M>0$ define
$$
\Phi_J(x)=-\int_{[0,M^2]^3}\operatorname{Tr}(m^2+x+t_1+t_2+t_3+K_J^2)^{-3}\,d^3 t,
\qquad
Z(x,J)=\mathbb E_0[W_{\rm geom}\exp(n_f\Phi_J(x)-xV/(4G))].
$$
This combines four logarithms at squared masses $m^2+x+jM^2$ with weights $(1,-3,3,-1)$ and factor one half. The three-resolvent-power trace is finite in four dimensions. The massive inverse at fixed $\Delta$ has norm at most $1/m$ (DS-G99e, DS-G99f, DS-G99g).

## The homogeneous gap equation and its nonzero branch

<!-- CLAIMS: C-004 -->
Set $J=0$ and write $\mathcal U(x)=-\log Z(x,0)$, the real effective potential for $x\ge0$. For a random expression $Y$ let $\langle Y\rangle_x$ denote its normalized average with the weight defining $Z(x,0)$. Differentiation gives the homogeneous gap equation at positive stationary $x$:
$$
0=\mathcal U'(x)
=\frac{\langle V\rangle_x}{4G}-n_f\langle \Phi_0'(x)\rangle_x,\qquad
\Phi_0'(x)=3\int_{[0,M^2]^3}\operatorname{Tr}(m^2+x+\textstyle\sum_i t_i+K_0^2)^{-4}\,d^3t .
$$
The first derivative is finite and continuous by the trace-class bounds and moment domination. The derivative $\Phi_0'(x)$ is strictly positive because the operator inside the trace is strictly positive with nonzero trace for every geometry sample. The $x=0$ law does not depend on $G$. Thus
$$
G_c=\frac{\langle V\rangle_{0}}{4n_f\langle\Phi_0'(0)\rangle_{0}}\in(0,\infty)
$$
is a sufficient onset bound. For $G>G_c$ the right derivative of the potential at zero is negative. The potential tends to infinity as $x\to\infty$ because $\exp[n_f\Phi_0(x)-x V/(4G)]\le\exp[-xV/(4G)]$ and $V>0$ samplewise. A global minimum exists and each global minimizer then has $x>0$ and solves the displayed gap equation. The two signs $\Delta=\pm\sqrt{x}$ have equal cost. This argument gives a sufficient onset condition and does not establish uniqueness of the positive gap or an exact threshold. As $G$ tends to zero every minimizer tends to zero, since for every $a>0$ the upper bound for $Z(x,0)$ on $x\ge a$ tends to zero while $Z(0,0)$ is independent of $G$ and positive (DS-G99g).

<!-- CLAIMS: C-005 -->
For cutoff removal use simultaneous coframe and gauge Fourier truncation and grid refinement, with a trace cutoff applied after forming the trace-class operator. The normalized weights and determinant derivatives converge on compact sets of $x\ge0$ by dominated convergence and uniform resolvent bounds for $m>0$. Uniformity of the potential on compact sets also follows from uniform bounds on its first derivative and positivity of the limiting normalizer. Any sequence of cutoff minimizers tending to infinity would give a weight tending samplewise to zero since $V$ is the positive limit of the sampled volumes. Their normalizers instead dominate the cutoff value at $x=0$, which tends to a positive value. The cutoff minimizers are therefore bounded, and every accumulation point minimizes the limiting potential (DS-G99e, DS-G99f, DS-G99g).

## Screening and off-shell response at the saddle

<!-- CLAIMS: C-006 -->
Fix a positive minimizing $x$ and a sign for $\Delta=\sqrt{x}$ or $-\sqrt{x}$. For periodic directions $u,v$ of the current source define $s_u=D_u\Phi_J(x)$ and $s_{uv}=D_uD_v\Phi_J(x)$. In the normalized law at this saddle the polarization is $-n_f\langle s_{uv}\rangle-n_f^2\operatorname{Cov}(s_u,s_v)$ and the unamputated vertex for direction $u$ is $\langle S\,iB(u)\,S\rangle-n_f\operatorname{Cov}(S,s_u)$, with $S=(m+iK_J+i\Delta\gamma_5)^{-1}$ and $B(u)=\sum_\mu B_\mu u_\mu$. The covariance is $\operatorname{Cov}(X,Y)=\langle XY\rangle-\langle X\rangle\langle Y\rangle$. These follow by differentiating the common determinant-weighted law. The trace and massive resolvent bounds apply at the same saddle, yielding finite matrix entries at every periodic transfer. For a bare transverse inverse $(|Q|^2+\mu_b^2)I$ the addition of $g_b$ times the transverse polarization can be inverted uniformly when $g_b\sup_Q\|\Pi(Q)\|<\mu_b^2$, with $\mu_b>0$ and $g_b\ge0$. If the positive saddle is isolated and has $\mathcal U''(x)>0$, the locally relaxed polarization is the Hessian at fixed $x$ minus the product of the two mixed source-gap derivatives divided by $\mathcal U''(x)$. Translation invariance forces each such mixed derivative to vanish at nonzero periodic transfer when $J=0$, since $x$ is constant and the source is then a nonconstant Fourier mode. The same absence of linear saddle shift at nonzero transfer applies to the vertex (DS-G99f, DS-G99g).

## Two-lapse stationary benchmark

<!-- CLAIMS: C-007 -->
Take an equal prior on constant lapses one and two with $T=I$, zero shift and no connection, $m=0.7$, $M=2.5$ and $n_f=1$. With Fourier cube radius ten, the sufficient-onset number is approximately $0.097441204633$. At $G=0.3$ a positive stationary gap is approximately $0.928431634735$ and the effective potential there is lower than at zero by $0.677259637061$. This example solves the finite-cube stationary equation and compares the two potential values. Its parameters and the general existence proof concern a homogeneous neutral pseudoscalar projection with fixed subtraction scale. Momentum-dependent pairing, competing channels, and removal of the Pauli–Villars scale remain open (DS-G99g).
