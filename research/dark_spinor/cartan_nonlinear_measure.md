# Interacting Cartan action and a local reduced quantum measure

<!-- CLAIMS: C-001 -->
Assume an invertible real coframe $e^a$ with internal metric $\eta=\operatorname{diag}(1,-1,-1,-1)$, a Lorentz connection $\omega^{ab}$, a second Lorentz-vector one-form $f^a$, and a grading one-form $b$. Internal indices $a,b,c,d=0,1,2,3$ are antisymmetrized in Lorentz bivectors. Let $U$ be a local compensator representative of $\mathrm{SU}(2,2)/\mathrm{SL}(2,\mathbb C)$. Under a full gauge transformation $g$, use $U\mapsto gUh^{-1}$, with the compensating $h\in\mathrm{SL}(2,\mathbb C)$ chosen in this local section. The components of the dressed connection $U^{-1}\mathcal C U+U^{-1}dU$ transform as the residual connection and residual tensors. The quantum construction below assumes this dressing chart, a vacuum without matter sources for the extra forms, and a positive reduced Newton coupling.

<!-- CLAIMS: C-002 -->
Let $R^{ab}=d\omega^{ab}+\omega^a{}_c\wedge\omega^{cb}$, $\epsilon_{0123}=1$, and $*_e$ be the coframe Hodge dual. The interacting action, with normalization $C$ and length $\ell$, bracket sign $\kappa=\pm1$, and coefficients $\beta,\gamma$, is
$$
\begin{aligned}
W^{ab}&=\ell^2R^{ab}-\kappa e^a\wedge e^b+\kappa f^a\wedge f^b,\\
S&=\frac{C}{\ell^4}\int\!\left(
  \epsilon_{abcd}[W^{ab}\wedge W^{cd}+\beta e^a\wedge e^b\wedge f^c\wedge f^d]
  +\gamma b\wedge *_e b\right).
\end{aligned}
$$
At $f=b=0$ the action reduces to the Euler term plus the Einstein–Cartan curvature and volume interactions. The equations for $f$ and $b$ are algebraic for fixed $e$ and $R$. They are satisfied at zero for every such background because the action is even in each extra form. For isotropic offset $\ell^2R^{ab}-\kappa e^a\wedge e^b=\chi e^a\wedge e^b$, write $f^a=F^a{}_i e^i$ and $A_f=\beta+2\kappa\chi$. In units of the common action density the full four-vector term is $2A_f[(\operatorname{tr}F)^2-\operatorname{tr}(F^2)]+24\det F$. Its zero-branch Hessian determinant is $-12884901888 A_f^{16}$. The invertible linearization at $A_f\ne0$, $C\gamma\ne0$ selects the solution $f=b=0$ locally for nearby coframes and curvatures (DS-G90, DS-G99o).

<!-- CLAIMS: C-003 -->
The nonlinear kinetic term contains $f\wedge f\wedge d\omega$. Drop the Euler density when computing the local bulk symplectic two-form and assume either an interior Cauchy patch or fixed boundary terms. The momentum of the spatial Lorentz connection is proportional, up to invertible internal bivector dualization, to the oriented area
$$
B_i^{ab}=(e_j^a e_k^b-e_j^b e_k^a)-(f_j^a f_k^b-f_j^b f_k^a),
\qquad (i,j,k)\;\text{cyclic in }(1,2,3).
$$
The matrix $J=\partial B/\partial(e,f)$ has 18 rows and 24 spatial coframe columns. At $e_i^0=0$, $e_i^a=\delta_i^a$ for $a=1,2,3$, its rank is 12 for $f_i^a=0$ and for $f_i^a=2e_i^a$. It is 15 for the spatial rows $e_1^a,2e_2^a,3e_3^a$, and 18 for the real row vectors $(1,2,0,1)$, $(2,0,3,0)$, and $(1,1,1,2)$. Scaling all of those last three rows by any nonzero constant rescales exactly the $f$ columns and preserves rank 18. The kinetic two-form on the spatial $(e,f,\omega)$ variables before constraints has rank $2\operatorname{rank}J$. These are ranks of the bulk kinetic map on field configurations. The off-branch tests do not impose the field equations (DS-G99n).

<!-- CLAIMS: C-004 -->
On the regular zero-field solution branch, the bulk symplectic potential pulls back to the Einstein–Cartan expression because the coefficient of $\delta\omega$ is the area $B$ and variations tangent to the branch have $\delta f=\delta b=0$. The ranks are computed before constraints. They preclude treating that neighborhood as a constant-rank kinetic system (DS-G99g, DS-G99n, DS-G99o).

<!-- CLAIMS: C-005 -->
For a formal local quantum effective theory, first restrict to the regular branch and perform the reduced Einstein–Cartan phase-space reduction in a chosen gauge chart. In a finite set of physical canonical pairs $(Q_A,P_A)$, where $A=1,\ldots,N$ counts retained pairs, use the ordinary Liouville measure $\prod_A dQ_A\,dP_A$ at each time slice in the phase-space weight $\exp(i\int (\sum_A P_A\dot Q_A-H_{\rm red})\,dt)$, with $H_{\rm red}$ the reduced Hamiltonian and $\hbar=1$. This prescription assumes that the chart, physical coordinate truncation, and Hamiltonian have already been specified. [Senjanović, Ann. Phys. 100, pp. 227–233](https://hrcak.srce.hr/file/489576#page=1).

<!-- CLAIMS: C-006 -->
The bare action and the branch-first prescription leave the global $\mathrm{SU}(2,2)$ constraint measure, quantum transitions between strata, the physical cutoff-independent correlators, and a unitary ultraviolet completion **NOT COMPUTED**.
