# Lorentz-invariant kinetic terms after the proposed SU(2,2) reduction

## Lorentz representation of the extra directions

<!-- CLAIMS: C-001 -->
Set $J=\begin{pmatrix}0&I_2\\I_2&0\end{pmatrix}$, where $I_2$ is the two-by-two identity. Use $\mathrm{SU}(2,2)=\{M:\det M=1,\ M^\dagger JM=J\}$, where $\dagger$ denotes conjugate transpose. A tangent generator has the form
$$
L=\begin{pmatrix}a&b\\c&-a^\dagger\end{pmatrix},
\qquad b^\dagger=-b,\quad c^\dagger=-c,\quad
\operatorname{Im}\operatorname{tr}a=0.
$$
These conditions follow from differentiating the determinant and Hermitian-form constraints. The embedded spin group is $D(s)=\operatorname{diag}(s,(s^\dagger)^{-1})$ with $\det s=1$. Its infinitesimal generators have $b=c=0$ and traceless $a$. The real trace of $a$ in the complement multiplies the grading $Q=\operatorname{diag}(I_2,-I_2)$ up to a normalization. The other eight real directions are the two anti-Hermitian off-diagonal blocks (DS-G17).

<!-- CLAIMS: C-002 -->
Use $X=x^0 I_2+\sum_{j=1}^3 x^j\sigma_j$ and $Y=y^0 I_2+\sum_{j=1}^3 y^j\sigma_j$ for Hermitian matrices, where $x^\mu,y^\mu$ are real and $\sigma_j$ are the Pauli matrices. Set $b=iX$ and $c=i\operatorname{adj}Y$, with $\operatorname{adj}$ the two-by-two adjugate and $i^2=-1$. Conjugation by $D(s)$ sends $b$ to $i s Xs^\dagger$. It sends $c$ to $i(s^\dagger)^{-1}(\operatorname{adj}Y)s^{-1}=i\operatorname{adj}(sYs^\dagger)$. The grading is invariant. Thus the complement carries a Lorentz scalar and two copies of the real Lorentz vector representation (DS-G17).

## Classification and energy sign

<!-- CLAIMS: C-003 -->
Take $\eta=\operatorname{diag}(1,-1,-1,-1)$ and a real symmetric internal bilinear form $B$ on the complement. Rotation invariance makes any pairing between two vector copies a time coefficient $\alpha$ and a spatial coefficient $\beta$ multiplying the spatial identity. The mixed time-space pairings vanish. An infinitesimal boost interchanges the time basis vector and one spatial basis vector, giving $\alpha+\beta=0$. A scalar-to-vector pairing has at most a time coefficient by rotation invariance, and the same boost forces it to vanish. Hence, after grouping the grading, upper copy, and lower copy, the general symmetric invariant form is
$$
B=\begin{pmatrix}
 \zeta&0&0\\
 0&k_{11}\eta&k_{12}\eta\\
 0&k_{12}\eta&k_{22}\eta
\end{pmatrix}.
$$
Here $\zeta$ is a real scalar norm coefficient and $K=(k_{rs})_{r,s=1,2}$ is a real symmetric matrix on the two copies. Both implementations impose all six infinitesimal invariances on the 45 independent entries of a symmetric nine-by-nine matrix and find the four free coefficients displayed above (DS-G18).

<!-- CLAIMS: C-004 -->
For any $K\ne0$ there is a real copy vector $u$ with $u^{\mathsf T}Ku\ne0$, where $\mathsf T$ denotes transpose. The temporal and spatial Lorentz basis directions with the same $u$ then have opposite norms. For an ordinary Yang–Mills kinetic term the quadratic electric and magnetic energy along one internal generator carries the sign of its norm. Therefore any nonzero kinetic block on the two Lorentz vector copies has both signs, even if the kinetic coefficients are only assumed invariant under the residual symmetry. Setting $K=0$ leaves both copies without an ordinary quadratic Yang–Mills kinetic term and still permits a positive grading coefficient $\zeta$ (DS-G16, DS-G18).

<!-- CLAIMS: C-005 -->
The classification assumes an internal coefficient multiplying the conventional spacetime contraction of gauge curvatures at the vacuum. Actions with tetrad contractions, algebraic constraints, or different derivative terms need separate analysis. The number and stability of propagating modes in such an action are **NOT COMPUTED** here.
