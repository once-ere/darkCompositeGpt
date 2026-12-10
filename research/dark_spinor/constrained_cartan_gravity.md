# A constrained Cartan gravity branch inside SU(2,2)

## Connection and curvature

<!-- CLAIMS: C-001 -->
Use frame metric $\eta=\operatorname{diag}(1,-1,-1,-1)$ with frame labels from 0 to 3. Let $\gamma^a$ have off-diagonal Pauli blocks $\sigma^a,\bar\sigma^a$, where the time blocks are both the identity and the spatial blocks have opposite signs. Write $M^{ab}=[\gamma^a,\gamma^b]/4$ for the Lorentz generators, with $[X,Y]=XY-YX$. For $\kappa=\pm1$ let
$$
P_\kappa^a=\frac i2\begin{pmatrix}0&\sigma^a\\\kappa\bar\sigma^a&0\end{pmatrix}.
$$
These generators are traceless and preserve the Hermitian form $J=\gamma^0$, in the sense $X^\dagger J+JX=0$. The matrix dagger denotes conjugate transpose. The brackets $[P_\kappa^a,P_\kappa^b]=-\kappa M^{ab}$ and $[M^{ab},P_\kappa^c]=\eta^{bc}P_\kappa^a-\eta^{ac}P_\kappa^b$ select one four-vector combination of the off-diagonal blocks (DS-G19).

<!-- CLAIMS: C-002 -->
Let $e^a$ be an invertible coframe, $\omega^{ab}$ an antisymmetric Lorentz connection, and $\ell>0$ a length. For $\mathcal B=\frac12\omega_{ab}M^{ab}+\ell^{-1}e_aP_\kappa^a$, lower frame labels with $\eta$. Write $R^{ab}=d\omega^{ab}+\omega^a{}_c\wedge\omega^{cb}$ and $T^a=de^a+\omega^a{}_b\wedge e^b$, with exterior derivative $d$ and product $\wedge$. The brackets give (DS-G19)
$$
d\mathcal B+\mathcal B\wedge\mathcal B=\tfrac12\mathcal F^{\rm L}_{ab}M^{ab}+\ell^{-1}T_aP_\kappa^a,\qquad
\mathcal F_{\rm L}^{ab}=R^{ab}-\kappa\ell^{-2}e^a\wedge e^b.
$$

## Projected curvature action

<!-- CLAIMS: C-003 -->
Use $S_{\rm C}=C\int\epsilon_{abcd}\mathcal F_{\rm L}^{ab}\wedge\mathcal F_{\rm L}^{cd}$ with $\epsilon_{0123}=1$ and constant $C$. The expansion gives the Lorentz Euler term, the cross term $-2\kappa\ell^{-2}\epsilon_{abcd}e^a\wedge e^b\wedge R^{cd}$, and $24\ell^{-4}\mathrm{vol}_e$, all with factor $C$. Here $\mathrm{vol}_e=e^0\wedge e^1\wedge e^2\wedge e^3$ and $\epsilon_{abcd}e^a\wedge e^b\wedge R^{cd}=2R_{\rm sc}\mathrm{vol}_e$ for the project scalar curvature $R_{\rm sc}$. Take $C=\ell^2/(64\pi G_N\kappa)$ with Newton's constant $G_N$. Up to the Euler term, the action is $-(16\pi G_N)^{-1}\int(R_{\rm sc}+2\Lambda)\mathrm{vol}_e$. The sign $\Lambda=-3\kappa/\ell^2$ uses the project field equation $G_{\mu\nu}-\Lambda g_{\mu\nu}=8\pi G_NT_{\mu\nu}$ for Einstein tensor $G_{\mu\nu}$, metric $g_{\mu\nu}$ and stress $T_{\mu\nu}$ (DS-G21).

<!-- CLAIMS: C-004 -->
The Lorentz Bianchi identity and integration by parts with fixed boundary give $\epsilon_{abcd}e^c\wedge T^d=0$ in the absence of matter spin current. The linear map on the 24 torsion components has full rank when the coframe is invertible. The coframe variation gives the vacuum Einstein equation. Adding matter with $\delta S_{\rm matter}=\tfrac12\int T_{\mu\nu}\delta g^{\mu\nu}\,\mathrm{vol}_e$ gives the stated sourced equation if the matter variation contains no independent spin current (DS-G20, DS-G21).

<!-- CLAIMS: C-005 -->
The curvature projection follows the classical construction of MacDowell and Mansouri and the Cartan account by Wise. The restriction of $\mathcal B$ and invertibility of $e$ are assumptions. A microscopic action dynamically selecting the restriction and determining $\ell$ is **NOT COMPUTED**. [MacDowell and Mansouri, 1977](https://doi.org/10.1103/PhysRevLett.38.739), [Wise, section 5.3](https://arxiv.org/pdf/gr-qc/0611154v2).
