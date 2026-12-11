# Auxiliary Cartan dynamics of the extra SU(2,2) connection directions

<!-- CLAIMS: C-001 -->
Take a local dressed connection $\widehat{\mathcal C}=U^{-1}\mathcal C U+U^{-1}dU$ built from an $\mathrm{SU}(2,2)$ connection $\mathcal C$ and a compensator $U$. The latter changes by left multiplication by the full group and right multiplication by the inverse residual $\mathrm{SL}(2,\mathbb C)$ transformation. Work in vacuum with an invertible real coframe $e^a$ and oriented volume $\mathrm{vol}_e=e^0\wedge e^1\wedge e^2\wedge e^3$. Let $\omega^{ab}$ be the Lorentz connection, $R^{ab}=d\omega^{ab}+\omega^a{}_c\wedge\omega^{cb}$ its curvature, and $\eta=\operatorname{diag}(1,-1,-1,-1)$ the frame metric. Write the other connection components as $\ell^{-1}e_aP_\kappa^a+\ell^{-1}f_aP_{-\kappa}^a+\ell^{-1}bQ$, with length $\ell>0$, $\kappa=\pm1$, second Lorentz-vector one-form $f^a$, grading one-form $b$, and $Q=\operatorname{diag}(I_2,-I_2)$. Here $P_\kappa^a$ is the off-diagonal matrix with upper block $i\sigma^a/2$ and lower block $i\kappa\bar\sigma^a/2$. The time Pauli blocks are both $I_2$ and the barred spatial blocks are negatives of the unbarred ones (DS-G19, DS-G27, DS-G89).

<!-- CLAIMS: C-002 -->
The mixed bracket $[P_\kappa^a,P_{-\kappa}^b]=(\kappa/2)\eta^{ab}Q$ is purely grading and $[Q,P_\kappa^a]$ has zero Lorentz projection. Thus the Lorentz projection of the curvature of the full dressed connection, multiplied by $\ell^2$, is $W^{ab}=\ell^2R^{ab}-\kappa e^a\wedge e^b+\kappa f^a\wedge f^b$. Choose the local action
$$
S=\frac{C}{\ell^4}\int\left[\epsilon_{abcd}\left(W^{ab}\wedge W^{cd}
   +\beta e^a\wedge e^b\wedge f^c\wedge f^d\right)+\gamma b\wedge *_e b\right].
$$
The orientation tensor has $\epsilon_{0123}=1$, $*_e$ is the Hodge star of the coframe metric, and $\beta,\gamma$ are real nonzero couplings. The dressed fields transform covariantly under the residual group and the contracted action is invariant. It is a proposed classical effective action with independent couplings (DS-G19, DS-G27, DS-G89).

<!-- CLAIMS: C-003 -->
At the reference curvature $\ell^2R^{ab}=\kappa e^a\wedge e^b$ and $f=b=0$, the action has no derivatives of $f$ or $b$. For $f^a=f^a{}_i e^i$, the extra wedge term divided by $\mathrm{vol}_e$ is $2[(\operatorname{tr}f)^2-\operatorname{tr}(f^2)]$. The bare wedge Hessian acts by $f\mapsto4[(\operatorname{tr}f)I_4-f^\mathsf T]$, with eigenvalues $12,4,-4$ of multiplicities $1,6,9$ in the chosen real component coordinates. The grading block is proportional to $2\gamma\eta$ and has rank four. The full auxiliary rank is 20 for $C\beta\gamma\ne0$. The stationary solution $f=b=0$ is locally unique by invertibility and continues for small changes in curvature and the invertible coframe. Eliminating these auxiliary fields on that branch leaves the Einstein–Cartan action with its Euler term and $\Lambda=-3\kappa/\ell^2$ in the project convention $G_{\mu\nu}-\Lambda g_{\mu\nu}=0$. The displayed eigenvalues describe algebraic stationarity (DS-G20, DS-G21, DS-G89, DS-G90).

<!-- CLAIMS: C-005 -->
The propagation of additional quantum noncompact degrees of freedom and quantum corrections to the auxiliary branch remain NOT COMPUTED.

<!-- CLAIMS: C-004 -->
For the diagnostic isotropic curvature $\ell^2R^{ab}-\kappa e^a\wedge e^b=\chi e^a\wedge e^b$, all 16 $f$ eigenvalues are multiplied by $\beta+2\kappa\chi$. With $\beta=\kappa=1$, the rank drops by 16 at $\chi=-1/2$, while the grading rank remains four. The curvature scan tests invertibility of elimination and does not assume every point is a vacuum solution (DS-G90, DS-G91).
