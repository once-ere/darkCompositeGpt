# Lord’s Weyl blocks in the M31 conventions

## Spin transformations and the Clifford basis

<!-- CLAIMS: C-001 -->
A point of M31 is represented by $X=x^0 I_2+\sum_{j=1}^3x^j\sigma_j$, where $x^\mu$ are real, $I_2$ is the two-by-two identity, and $\sigma_j$ are the Pauli matrices. The matrix $s$ of a unit bi-quaternion satisfies $\det s=1$. Its Lorentz action is $X\mapsto sXs^\dagger$, where $\dagger$ denotes conjugate transpose. Let $\operatorname{adj}X$ denote the two-by-two adjugate. Lord’s (4-1) and (4-5) give the Dirac lift and vector Clifford matrix in the order (L-S01, L-S02, L-S05)
$$
S_{\rm L}(s)=\operatorname{diag}\!\left(s,(s^\dagger)^{-1}\right),
\qquad
\gamma_{\rm L}(X)=\begin{pmatrix}0&X\\ \operatorname{adj}X&0\end{pmatrix}.
$$
Since the adjugate reverses products and $\operatorname{adj}s=s^{-1}$, block multiplication gives $S_{\rm L}(s)\gamma_{\rm L}(X)S_{\rm L}(s)^{-1}=\gamma_{\rm L}(sXs^\dagger)$.

<!-- CLAIMS: C-002 -->
In the supplied M31 context Definition 8.3, the upper two components carry $(s^\dagger)^{-1}$ and the lower two carry $s$. The constant block exchange $P=\begin{pmatrix}0&I_2\\I_2&0\end{pmatrix}$ therefore gives $S_{\rm LL}=P S_{\rm L}P$. For $\eta=\operatorname{diag}(1,-1,-1,-1)$, define $x_\mu=\eta_{\mu\nu}x^\nu$, summing over $\nu=0,1,2,3$. In this relation $\gamma^\mu_{\rm LL}$ are the context’s gamma matrices with upper labels. Then (L-S08)
$$
P\gamma_{\rm L}(X)P
=\gamma_{\rm L}(\operatorname{adj}X)
=\sum_{\mu=0}^3 x_\mu\gamma^\mu_{\rm LL}.
$$
The second equality uses $\operatorname{adj}X=x^0I_2-\sum_jx^j\sigma_j$. Consequently $S_{\rm LL}$ conjugates the covariant Clifford contraction for $X$ to that for $sXs^\dagger$. For a local spinor derivative $D_{\rm L}=d-\mathcal A_{\rm L}$, with $d$ a directional derivative and $\mathcal A_{\rm L}$ the spin-connection matrix, its matrix in the M31 block order is $P D_{\rm L}P=d-P\mathcal A_{\rm L}P$ since $P$ is constant (L-D07, L-S08).

<!-- CLAIMS: C-003 -->
The context defines chirality by $\gamma^{\rm ch}_{\rm LL}=i\gamma^0_{\rm LL}\gamma^1_{\rm LL}\gamma^2_{\rm LL}\gamma^3_{\rm LL}$ with $i^2=-1$. It defines $C_{\rm LL}=i\gamma^2_{\rm LL}\gamma^0_{\rm LL}$ for the antisymmetric spinor contraction. The exchange changes the sign of each individual matrix by conjugation. Their product in the spin-singlet contraction has $P^{\mathsf T}(C_{\rm LL}\gamma^{\rm ch}_{\rm LL})P=C_{\rm LL}\gamma^{\rm ch}_{\rm LL}$, where $\mathsf T$ denotes transpose. In particular, swapping the components in a formula written with both factors preserves that bilinear contraction (L-S08).

## Relation to the Lorentz super-loop

<!-- CLAIMS: C-004 -->
In Definition 6.13 of the supplied context, write $b$ for the two-by-two matrix of the bi-quaternion that labels a spinor-charge coordinate, and $v$ for the matrix of the compact quaternion automorphism. Let $\epsilon=i\sigma_2$. The two-column Weyl coordinate is $Z(b)=\epsilon^{-1}b^{\mathsf T}$. Theorem 6.14 acts by $b\mapsto vbs^{-1}$. Transposition reverses the multiplication, and $s^{\mathsf T}\epsilon s=\epsilon$ gives $\epsilon^{-1}(s^{-1})^{\mathsf T}\epsilon=s$. Thus (L-S09)
$$
Z(vbs^{-1})=sZ(b)v^{\mathsf T}.
$$
Each column carries the $s$ block, which is lower in the supplied M31 Dirac order and upper in Lord’s. The right factor rotates the two columns. The project’s dark Dirac field instead carries an independent compact adjoint index. On those adjoint components the central element $-\mathbf1_2$ acts trivially, by conjugation on the Pauli generators. The central $-I_2$ of the spin group acts as $-I_4$ on the Dirac column, where $I_4$ is the four-by-four identity. Thus the simultaneous central pair has distinct actions in the context’s Weyl isodoublet and in the proposed dark adjoint model (L-S09).
