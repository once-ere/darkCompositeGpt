# How a transverse coupling changes the joint screened gap

## A gauge-covariant probe map

<!-- CLAIMS: C-001 -->
Let $A_\mu$ be the external Abelian gauge potential and $F_{ji}=\partial_j A_i-\partial_i A_j$ its spatial field strength for $i,j=1,2,3$. A gauge transformation sends $A_\mu$ to $A_\mu+\partial_\mu\chi$ for a scalar parameter $\chi$. The field strength is invariant because the partial derivatives commute. In the parabolic paired band of DS-B99g, keep the time component of the probe equal to $A_0$ and replace each spatial component by $A_i-\alpha(\ell^2-\nabla^2)^{-1}\sum_j\partial_jF_{ji}$ with $\ell=0.45$ and $\nabla^2=\sum_j\partial_j^2$. The inverse acts on spatial coordinates at fixed Euclidean time. The modified potential transforms by the same derivative of $\chi$. The zero-field fermion inverse propagator and normalized charge are unchanged. The Ward identities, which follow from background gauge invariance, continue to hold (DS-B99c, DS-B99g, DS-B99i).

<!-- CLAIMS: C-002 -->
Write $Q=(\eta,\mathbf q)$ for the external Euclidean transfer and $q=|\mathbf q|$. A transverse spatial component is perpendicular to $\mathbf q$. The probe map multiplies it by $H_\alpha(q)=1+\alpha q^2/(\ell^2+q^2)$ and leaves the time and longitudinal components unchanged. At $q=0$ it is the identity. The chain rule multiplies the single transverse vertex by $H_\alpha$ and the coefficient of the two transverse probes at $Q$ and $-Q$ by $H_\alpha^2$. The latter includes the contact term from differentiating the fermion inverse propagator twice with respect to the probe (DS-B99g, DS-B99i).

## Screened response with the new coupling

<!-- CLAIMS: C-003 -->
Let $d$ be the coefficient of $b(P)=\exp(-p_0^2-|\mathbf p|^2)$ in the gap at fermion momentum $P=(p_0,\mathbf p)$. Use the same gap source, pairing shell and projection as DS-B99g. Write $K_T(d;Q)$ and $\chi_d(Q)$ for the original absolute transverse and density polarizations of the band, and $\Gamma_T$ for its original transverse vertex. Couple the band to $H_\alpha(A+B)$, where $A$ is one transverse gauge amplitude and $B$ its auxiliary amplitude. In the quadratic form replace $k=g^2K_T$ by $k_\alpha=g^2H_\alpha^2K_T$. The bare gauge inverse is $a=q^2+\eta^2+0.09$, the auxiliary bare variance is $f=0.7/[1+(\eta/0.15)^2]$, and $g^2=0.16$. Gaussian elimination gives $Z_\alpha=(1+fk_\alpha)^{-1}$, gauge covariance $(a+k_\alpha Z_\alpha)^{-1}$, and dressed transverse vertex $H_\alpha Z_\alpha\Gamma_T$. The density exchange is $(q^2+0.09+g^2\chi_d)^{-1}$ at fixed $d$ (DS-B99g, DS-B99i).

<!-- CLAIMS: C-004 -->
For $0\le d\le0.01$ and $0\le\alpha\le0.1$, DS-B99h gives $K_T>-0.130$ and $H_\alpha^2\le1.21$. Then $1+fk_\alpha>0.982$ and $a+k_\alpha Z_\alpha>q^2+\eta^2+0.064$. The density inverse retains its earlier lower bound. These inequalities give positive denominators over the full Euclidean transfer domain. Define the bare variance $U=a^{-1}+f$ of $A+B$, and set $s=H_\alpha^2$. Inverting the quadratic form gives the screened exchange through $H_\alpha(A+B)$ as $s U/[1+g^2 K_TsU]$ (DS-B99h, DS-B99i).

<!-- CLAIMS: C-005 -->
At fixed $d$ the derivative of the screened exchange with respect to $s$ is $U/[1+g^2K_TsU]^2>0$. Since the transfer weight of DS-B99g is positive for $q>0$, its exchange average $\Lambda(d,\alpha)$ strictly increases with $\alpha$ at each fixed $d$. The scalar gap equation is $d=6\Lambda(d,\alpha)I(d)$, where $I(d)>0$ is the pairing-shell integral with basis $b$ and parabolic density of states. Thus equations at distinct choices of $\alpha$ cannot share a root in the stated interval. The argument applies to the continuum transfer integrals (DS-B99g, DS-B99i).

## Joint numerical comparison

<!-- CLAIMS: C-006 -->
On the transfer-order-20 mesh, $d$ changes from approximately $0.00939549$ at $\alpha=0$ to $0.00970646$ at $\alpha=0.1$, an increase of about $3.31$ percent. At $\eta=0.08$ and $q=0.45$, the new transverse exchange is approximately $4.21414$ and the multiplier of the original transverse vertex is about $1.04738$, compared with $3.82859$ and $0.997737$ at $\alpha=0$. The entire iteration is repeated for each choice and a finer quadrature is archived. Wolfram checks the shell integral and the matrix elimination with the Rust exchange and polarization supplied as inputs (DS-B99i).

<!-- CLAIMS: C-007 -->
![Computed gap amplitudes under the two transverse probe maps (DS-B99i).](sl2_transverse_choice_figure.pdf)

<!-- CLAIMS: C-008 -->
The different gap amplitudes arise from two choices of the transverse coupling that preserve the same charge normalization and Ward identities and act on the same candidate zero-field propagator when the gap amplitude is held fixed. The fitted propagators then differ through their distinct gap amplitudes. The comparison shows why those inputs leave the transverse response undetermined. Matching the coupling to a microscopic $\mathrm{SL}(2,\mathbb C)$ theory requires its interacting link and coframe measure and the corresponding fermion vertex equation (DS-B99i).
