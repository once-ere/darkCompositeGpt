# Lord’s gauge theory of gravitation, read and understood

## Scope and reading order

<!-- CLAIMS: C-001 -->
This supplement reconstructs the formulas used from E. A. Lord, “General relativity from gauge invariance,” in the order needed to couple the proposed dark Dirac field on M31. The parenthesized equation numbers are Lord’s. The Section 4 and 5 CSV ledgers give the printed page and the scope of an executable check for each numbered entry. Point-jet checks establish local compatibility, and the sourced gravity equations use a conditional curvature and stress-tensor identification.

<!-- CLAIMS: C-002 -->
Set $c=\hbar=1$, with $c$ the speed of light and $\hbar$ the reduced Planck constant. Frame labels and coordinate labels each run from 0 to 3. The signature is $(+---)$. Write $q$ or $q_{\rm L}$ for Lord’s auxiliary coupling and $g_d$ for the compact dark-gauge coupling. A prime denotes transformed components. In the Lord derivation $g$ denotes the spacetime metric. A repeated dummy label is summed over its stipulated range. The symbol $A$ acquires a new definition when moving from Lord’s curvature variables to the separate dark gauge connection.

## M31 and Lord’s local spin group, Eqs. (4-1)–(4-5) and (4-30)

### Spin transformations and the Clifford basis

<!-- CLAIMS: C-003 -->
A point of M31 is represented by $X=x^0 I_2+\sum_{j=1}^3x^j\sigma_j$, where $x^\mu$ are real, $I_2$ is the two-by-two identity, and $\sigma_j$ are the Pauli matrices. The matrix $s$ of a unit bi-quaternion satisfies $\det s=1$. Its Lorentz action is $X\mapsto sXs^\dagger$, where $\dagger$ denotes conjugate transpose. Let $\operatorname{adj}X$ denote the two-by-two adjugate. Lord’s (4-1) and (4-5) give the Dirac lift and vector Clifford matrix in the order (L-S01, L-S02, L-S05)
$$
S_{\rm L}(s)=\operatorname{diag}\!\left(s,(s^\dagger)^{-1}\right),
\qquad
\gamma_{\rm L}(X)=\begin{pmatrix}0&X\\ \operatorname{adj}X&0\end{pmatrix}.
$$
Since the adjugate reverses products and $\operatorname{adj}s=s^{-1}$, block multiplication gives $S_{\rm L}(s)\gamma_{\rm L}(X)S_{\rm L}(s)^{-1}=\gamma_{\rm L}(sXs^\dagger)$.

<!-- CLAIMS: C-004 -->
In the supplied M31 context Definition 8.3, the upper two components carry $(s^\dagger)^{-1}$ and the lower two carry $s$. The constant block exchange $P=\begin{pmatrix}0&I_2\\I_2&0\end{pmatrix}$ therefore gives $S_{\rm LL}=P S_{\rm L}P$. For $\eta=\operatorname{diag}(1,-1,-1,-1)$, define $x_\mu=\eta_{\mu\nu}x^\nu$, summing over $\nu=0,1,2,3$. In this relation $\gamma^\mu_{\rm LL}$ are the context’s gamma matrices with upper labels. Then (L-S08)
$$
P\gamma_{\rm L}(X)P
=\gamma_{\rm L}(\operatorname{adj}X)
=\sum_{\mu=0}^3 x_\mu\gamma^\mu_{\rm LL}.
$$
The second equality uses $\operatorname{adj}X=x^0I_2-\sum_jx^j\sigma_j$. Consequently $S_{\rm LL}$ conjugates the covariant Clifford contraction for $X$ to that for $sXs^\dagger$. For a local spinor derivative $D_{\rm L}=d-\mathcal A_{\rm L}$, with $d$ a directional derivative and $\mathcal A_{\rm L}$ the spin-connection matrix, its matrix in the M31 block order is $P D_{\rm L}P=d-P\mathcal A_{\rm L}P$ since $P$ is constant (L-D07, L-S08).

<!-- CLAIMS: C-005 -->
The context defines chirality by $\gamma^{\rm ch}_{\rm LL}=i\gamma^0_{\rm LL}\gamma^1_{\rm LL}\gamma^2_{\rm LL}\gamma^3_{\rm LL}$ with $i^2=-1$. It defines $C_{\rm LL}=i\gamma^2_{\rm LL}\gamma^0_{\rm LL}$ for the antisymmetric spinor contraction. The exchange changes the sign of each individual matrix by conjugation. Their product in the spin-singlet contraction has $P^{\mathsf T}(C_{\rm LL}\gamma^{\rm ch}_{\rm LL})P=C_{\rm LL}\gamma^{\rm ch}_{\rm LL}$, where $\mathsf T$ denotes transpose. In particular, swapping the components in a formula written with both factors preserves that bilinear contraction (L-S08).

### Relation to the Lorentz super-loop

<!-- CLAIMS: C-006 -->
In Definition 6.13 of the supplied context, write $b$ for the two-by-two matrix of the bi-quaternion that labels a spinor-charge coordinate, and $v$ for the matrix of the compact quaternion automorphism. Let $\epsilon=i\sigma_2$. The two-column Weyl coordinate is $Z(b)=\epsilon^{-1}b^{\mathsf T}$. Theorem 6.14 acts by $b\mapsto vbs^{-1}$. Transposition reverses the multiplication, and $s^{\mathsf T}\epsilon s=\epsilon$ gives $\epsilon^{-1}(s^{-1})^{\mathsf T}\epsilon=s$. Thus (L-S09)
$$
Z(vbs^{-1})=sZ(b)v^{\mathsf T}.
$$
Each column carries the $s$ block, which is lower in the supplied M31 Dirac order and upper in Lord’s. The right factor rotates the two columns. The project’s dark Dirac field instead carries an independent compact adjoint index. On those adjoint components the central element $-\mathbf1_2$ acts trivially, by conjugation on the Pauli generators. The central $-I_2$ of the spin group acts as $-I_4$ on the Dirac column, where $I_4$ is the four-by-four identity. Thus the simultaneous central pair has distinct actions in the context’s Weyl isodoublet and in the proposed dark adjoint model (L-S09).

### The double cover and a boost

<!-- CLAIMS: C-007 -->
In this group calculation set $A=s$ and $D(A)=S_{\rm L}(s)$. Write $\mathrm{SO}_0(3,1)$ for the connected component of the identity in the real Lorentz group. A continuous transformation in the image lies in that component because $\mathrm{SL}(2,\mathbb C)$ is connected. To see connectedness, polar decomposition writes $A$ as a unitary determinant-one factor and a positive Hermitian determinant-one factor. The first factor is parametrized by the unit sphere in four real dimensions. The second is the exponential of a traceless Hermitian two-by-two matrix. Both factors can be joined to the identity. The infinitesimal image contains six independent variations generated by $\sigma_j/2$ and $-i\sigma_j/2$ (L-S03). The target has real dimension six because its tangent generators are antisymmetric after lowering one index with the Lorentz metric. The inverse function theorem therefore puts a neighborhood of the identity in the image. An open subgroup of the connected target is the full target since its other cosets would be open too.

<!-- CLAIMS: C-008 -->
If $AXA^\dagger=X$ for all Hermitian $X$, take $X=I_2$ to find $A^\dagger=A^{-1}$. Then $A$ commutes with every $\sigma_j$. The Pauli commutant is scalar (L-S06), so the determinant condition gives $A=\pm I_2$. Thus each proper orthochronous Lorentz transformation has two lifts. For example, $A=\operatorname{diag}(e^{\zeta/2},e^{-\zeta/2})$ for real rapidity $\zeta$ multiplies $x^0+x^3$ and $x^0-x^3$ by $e^\zeta$ and $e^{-\zeta}$ respectively and keeps the off-diagonal entries of $X$. Substituting those entries in the matrix of a point gives the boost with $x'^0=x^0\cosh\zeta+x^3\sinh\zeta$ and $x'^3=x^3\cosh\zeta+x^0\sinh\zeta$.

### A kinematic residual subgroup of the noncompact factor

<!-- CLAIMS: C-009 -->
Let $J=\begin{pmatrix}0&I_2\\I_2&0\end{pmatrix}$, a Hermitian form of signature $(2,2)$. Define $\mathrm{SU}(2,2)$ here as the complex four-by-four matrices $M$ with $\det M=1$ and $M^\dagger J M=J$. The lift $D(A)$ lies in this group by block multiplication and has determinant $\det A/\overline{\det A}=1$ (L-S01). 
In the dark model, the compact $\mathrm{SU}(2)_d$ acts on a separate internal index of the spinor.

<!-- CLAIMS: C-010 -->
Consider two candidate vacuum tensors in the noncompact factor. The grading is $Q=\operatorname{diag}(I_2,-I_2)$ and the antisymmetric tensor is $W=\operatorname{diag}(\varepsilon,0_2)$, where $\varepsilon=i\sigma_2$ and $0_2$ is the two-by-two zero matrix. They transform by $Q\mapsto M Q M^{-1}$ and $W\mapsto M W M^{\mathsf T}$. The matrix $Q$ is traceless and satisfies $Q^\dagger J+JQ=0$, the infinitesimal form condition, so it belongs to the Lie algebra (L-S04).

<!-- CLAIMS: C-011 -->
The stabilizer of both tensors is the set of group elements that fix both. Fixing $Q$ forces the off-diagonal blocks of $M$ to vanish. Write $M=\operatorname{diag}(A,B)$. Since $A^\dagger B=I_2$ from $M^\dagger J M=J$, $B=(A^\dagger)^{-1}$. Fixing $W$ then requires $A\varepsilon A^{\mathsf T}=\varepsilon$. For any two-by-two matrix, direct multiplication gives $A\varepsilon A^{\mathsf T}=(\det A)\varepsilon$. Hence $\det A=1$, and every remaining matrix is $D(A)$. Conversely those lifts fix both tensors. This identifies their joint stabilizer exactly with Lord's local spin group (L-S01, L-S04, L-S07).

<!-- CLAIMS: C-012 -->
This is an algebraic construction of candidate vacuum symmetries. A gauge-invariant action selecting these tensors as a stable vacuum, the noncompact gauge spectrum, and unitarity are **NOT COMPUTED**.

## Frame derivatives, covariance and the connection, Eqs. (4-6)–(4-25)

### Product rule and bracket

<!-- CLAIMS: C-013 -->
Let $(t,x,y,z)$ be local coordinates and let $d_a=E_a{}^\mu\partial_\mu$ be four independent directional derivatives, with $a,\mu=0,1,2,3$. Let $A$ and $B$ be matrix fields and $C_0$ a constant matrix. Each $d_a$ acts on matrix entries. Ordinary partial differentiation in the stated order gives Lord’s Eq. (4-6)
$$
d_a(AB)=(d_a A)B+A(d_aB),\qquad d_aC_0=0 .
$$
The identity holds for a noncommuting matrix product because differentiation acts before multiplying the unchanged factor in its original place. Both exact checks use such matrices (L-D39).

<!-- CLAIMS: C-014 -->
Write $[d_a,d_b]=d_a d_b-d_b d_a=X_{ab}{}^c d_c$ as in (4-7), with $X_{ab}{}^c$ the frame bracket coefficients. Applying both derivatives to a scalar function cancels its second derivatives because coordinate partials commute. If $E^{-1}$ is the inverse frame array, the remaining coefficient is
$$
X_{ab}{}^c=(d_a E_b{}^\mu-d_b E_a{}^\mu)(E^{-1})_\mu{}^c .
$$
The earlier noncoordinate witness and the new variable diagonal examples verify the bracket and its coefficients (L-D16, L-D40).

### Cyclic identity and nonzero witness

<!-- CLAIMS: C-015 -->
For any smooth scalar $f$, the commutator $[d_a,f d_e]$ equals $(d_a f)d_e+f[d_a,d_e]$. Use $f=X_{bc}{}^e$ and the cyclic Jacobi identity for the operator bracket. Comparing coefficients of $d_f$ gives (4-7a), with $f$ now an output frame index and the sum over the three cycles of $(a,b,c)$ (L-D40).
$$
\sum_{\rm cyc(a,b,c)}
\left(d_a X_{bc}{}^f+ X_{bc}{}^e X_{ae}{}^f\right)=0 .
$$

<!-- CLAIMS: C-016 -->
In the Wolfram example $d_0=\partial_t$, $d_1=(1+t)\partial_x$, $d_2=(2+x)\partial_y$, and $d_3=(3+y)\partial_z$ on a patch with nonzero frame factors. The bracket coefficients include $X_{01}{}^1=1/(1+t)$ and $X_{12}{}^2=(1+t)/(2+x)$. In the $(0,1,2)$ cycle with output 2, the derivative contribution is $+1/(2+x)$ and the quadratic contribution is $-1/(2+x)$. Both terms are nonzero and their sum vanishes in the two independent frame witnesses (L-D40).

### Weyl generators and massive rank-two test

<!-- CLAIMS: C-017 -->
Use signature $(+---)$, four-component Dirac matrices $\gamma^a$ with anticommutator $2\eta^{ab}I_4$, and their chiral Weyl blocks $\sigma^a$ and $\bar\sigma^a$. Here $a,b,c,d$ run over the four frame axes. A Clifford bivector is $\gamma^{ab}=[\gamma^a,\gamma^b]/2$. The infinitesimal generator $\gamma^{ab}/2$ has upper block $(\sigma^a\bar\sigma^b-\sigma^b\bar\sigma^a)/4$. Its vector action by commutator is $[\gamma^{ab}/2,\gamma_c]=\delta^b_c\gamma^a-\delta^a_c\gamma^b$. These relations verify the $1/4$ in Lord’s (4-9), including a varying Weyl basis (L-D50).

<!-- CLAIMS: C-018 -->
The rank-two Bargmann–Wigner field is a symmetric matrix $\Psi$ of two lower Dirac indices. Equation (4-11) acts with $\gamma^a d_a$ on its first index, with right side $m\Psi$. A first jet specifies a field value and all its derivatives at a point. In the massive witness a nonzero symmetric $\Psi$ and its derivatives satisfy that equation in the initial frame. After the local spin and frame transformation, the bare derivative gives a nonzero residual. Replacing it by $D_a\Psi=d_a\Psi-\mathcal A_a\Psi-\Psi\mathcal A_a^{\mathsf T}$, where $\mathcal A_a$ is the corrected spin connection, cancels the residual. The witness checks (4-11)–(4-14) as an operator and pointwise equation comparison (L-D45, L-D51).

### Varying Clifford basis and fixed Lorentz rotation

<!-- CLAIMS: C-019 -->
Let $\sigma^a$ denote the upper Weyl block of a local Dirac matrix $\gamma^a$ and let $\bar\sigma^a$ be its lower block. Frame labels $a,b,c,e,f,h$ run from 0 to 3. Let $s(x)\in\mathrm{SL}(2,\mathbb C)$ vary on the local patch and let $S(x)=\operatorname{diag}(s,(s^\dagger)^{-1})$. Starting from constant Weyl matrices $\sigma^a_0$, form $\sigma^a(x)=s(x)\sigma_0^a s(x)^\dagger$. For a fixed proper orthochronous Lorentz rotation $\Lambda^a{}_b$ choose its constant two-spinor representative $\ell_0$ so that $\sigma_0^a=\Lambda^a{}_b\ell_0\sigma_0^b\ell_0^\dagger$. Then $\ell(x)=s(x)\ell_0s(x)^{-1}$ satisfies Eq. (4-8). Its Dirac lift $L$ satisfies $\gamma^a=\Lambda^a{}_b L\gamma^bL^{-1}$ in this moving representation. The checks use a spatial rotation by $\pi$ and a nonconstant $s(x)$, so $d_aL$ is nonzero (L-D44).

### Tensor spinor derivative

<!-- CLAIMS: C-020 -->
Write $R_a{}^b=(\Lambda^{-1})^b{}_a$ and $d'_a=R_a{}^b d_b$. For a rank-two spinor with both spin slots lower, write $\Psi$ for its matrix of components. Apply $\Psi'=L\Psi L^{\mathsf T}$ and $D_a\Psi=d_a\Psi-\mathcal A_a\Psi-\Psi\mathcal A_a^{\mathsf T}$, where $\mathcal A_a$ is the spin connection. Leibniz differentiation gives one derivative of $L$ from each slot. For arbitrary rank the same rule inserts the connection once on each lower spinor slot. In the two-slot check the differentiated transformation gives a nonzero extra term before adding the connections, illustrating the loss of covariance for the bare derivative used in (4-11)–(4-12) (L-D45).

<!-- CLAIMS: C-021 -->
With $K'_a=(d'_aL)L^{-1}$ the corrected connection law is (L-D07, L-D45)
$$
\mathcal A'_a=R_a{}^b L\mathcal A_b L^{-1}+K'_a,\qquad
D'_a\Psi'=R_a{}^b L(D_b\Psi)L^{\mathsf T}.
$$
The inhomogeneous part of (4-14) needs the plus on $(d'_aL)L^{-1}$ for the minus-connection derivative in (4-13). The frame-fixed specialization uses the same sign in (4-31). Equation (4-30) acts by a copy of the spin lift on each spinor slot, by similarity on the gamma matrices, and leaves the local convention $\gamma^5=i\gamma^0\gamma^1\gamma^2\gamma^3$ invariant. The rank-two witness checks these specific transformations (L-D07, L-D45, L-D46).

### Auxiliary field and derivative trace

<!-- CLAIMS: C-022 -->
Let $q_{\rm L}$ denote Lord’s nonzero coupling. Define $\gamma_{bc}=[\gamma_b,\gamma_c]/2$ with $[P,Q]=PQ-QP$ and let $\gamma_b=\eta_{ba}\gamma^a$, with diagonal signature $(+---)$. For the fully ordered sum $\mathcal A_a=(q_{\rm L}/2)a_{abc}\gamma^{bc}$ with $a_{abc}=-a_{acb}$ and an ordinary four-component Dirac trace, extract $a_{abc}=-(4q_{\rm L})^{-1}\operatorname{tr}(\gamma_{bc}\mathcal A_a)$. In a constant frame rotation $\gamma'_{bc}=R_b{}^fR_c{}^h L\gamma_{fh}L^{-1}$, so the corrected law for (4-16) is (L-D11, L-D17, L-D47)
$$
a'_{abc}=R_a{}^e R_b{}^f R_c{}^h a_{efh}
-\frac{1}{4q_{\rm L}}\operatorname{tr}(\gamma'_{bc}K'_a).
$$
The third frame matrix supplies the missing free lower slot in the printed homogeneous term. In (4-32) set the frame transformation to the identity. The resulting local shift is $-\operatorname{tr}(\gamma'_{bc}K'_a)/(4q_{\rm L})$ (L-D17).

<!-- CLAIMS: C-023 -->
Define $M_{ba}{}^e=\tfrac14\operatorname{tr}[(d_a\gamma_b)\gamma^e]$. Equations (4-21)–(4-23) follow by applying $d'_a$ to the rotated $\gamma'_b$. The derivative of the spin similarity adds $[K'_a,\gamma'_b]$. Therefore the ordinary-trace shift is $+\tfrac12\operatorname{tr}(K'_a\gamma'_b{}^e)$ with $\gamma'_b{}^e=[\gamma'_b,\gamma'{}^e]/2$. The auxiliary term $2q_{\rm L}a'_{ab}{}^e$, with the last slot raised by $\eta$, has the opposite shift. Their sum $C'_{ba}{}^e=2q_{\rm L}a'_{ab}{}^e+M'_{ba}{}^e$ transforms as a frame tensor. Both shifts and their cancellation were checked for the nonidentity rotation, extending the earlier frame-fixed witness (L-D18, L-D44, L-D47).

### Dual connection signs

<!-- CLAIMS: C-024 -->
Let $d_a$ be a frame derivative that obeys the product rule. Frame labels $a,b,c,e,f$ range from 0 to 3. The coefficients $C_{ba}{}^e$ have field slot $b$, derivative slot $a$ and output slot $e$. Define the derivative of a frame covector $u_b$ as $D_a u_b=d_a u_b-C_{ba}{}^e u_e$. Extend $D_a$ on contractions by the Leibniz rule. For an upper frame vector $v^b$, require $D_a(u_bv^b)=d_a(u_bv^b)$ for any such covector. The connection terms must cancel under contraction. This requires $D_a v^b=d_a v^b+C_{ea}{}^b v^e$. The two signs agree with Lord’s Eqs. (4-17) and (4-18) (L-D41).

### Correct justification for metric skew-symmetry

<!-- CLAIMS: C-025 -->
Use constant frame metric $\eta_{be}$ of signature $(+---)$ and frame gamma matrices $\gamma_b$ with $\{\gamma_b,\gamma_e\}=2\eta_{be}I_4$. The anticommutator is $\{P,Q\}=PQ+QP$, and $I_4$ is the four-by-four identity. Write $\mathcal A_a$ for the spin connection with the derivative sign $d_a-\mathcal A_a$ on spinors. On matrices the spin derivative is $\mathcal D_a^{\rm spin}=d_a-[\mathcal A_a,\cdot]$ with $[P,Q]=PQ-QP$. Use Lord’s compatibility equation $\mathcal D_a^{\rm spin}\gamma_b=C_{ba}{}^f\gamma_f$ (L-D10, L-D11).

<!-- CLAIMS: C-026 -->
The matrix derivative kills the constant scalar multiple of $I_4$. Apply it to the anticommutator, keeping the order of both products. This gives
$$
0=\{C_{ba}{}^f\gamma_f,\gamma_e\}+
\{\gamma_b,C_{ea}{}^f\gamma_f\}=2(C_{bae}+C_{eab})I_4,
\qquad
C_{bae}=C_{ba}{}^f\eta_{fe}.
$$
The result $C_{bae}=-C_{eab}$ is the statement in (4-24). Its adjoining prose infers that $(d_a\gamma_b)\gamma_e=-\gamma_b(d_a\gamma_e)$. Constancy of the metric gives the differentiated anticommutator with all four products. The stronger two-product claim fails for a local spin similarity. In the checked witness $d_a\gamma_0=0$ and $d_a\gamma_1$ is a nonzero multiple of $\gamma_2$, so $d_a(\gamma_0\gamma_1)$ is nonzero (L-D42).

### Volume form, Eq. (4-25)

<!-- CLAIMS: C-027 -->
For the volume components $\epsilon_{abcd}$ normalized by $\epsilon_{0123}=1$, define $B_a{}^f=C_{ae}{}^f$ for a fixed derivative slot $e$. Each lower slot in $D_e\epsilon_{abcd}$ subtracts its connection term. The four insertions sum to $-\operatorname{tr}(B)\epsilon_{abcd}$. For a metric-compatible $B$, this trace is zero. The minus sign is needed in the intermediate line of (4-25) (L-D19).

## From frame to spacetime curvature, Eqs. (4-33)–(4-51)

### Covector projection

<!-- CLAIMS: C-028 -->
Let $h_b{}^\mu$ be a nonsingular reference array, where $\mu$ is a coordinate component and $b$ a frame component. Its inverse is $e_\mu{}^b$. Lord’s (4-35) projects a coordinate covector as $u_b=h_b{}^\mu u_\mu$. The upper frame vector is $v^b=e_\mu{}^b v^\mu$, so $u_b v^b=u_\mu v^\mu$. The check uses nondiagonal reference arrays in both implementations and recovers the original covector by the inverse projection (L-D43).

### Reference frame corrections, Eqs. (4-37) and (4-38)

<!-- CLAIMS: C-029 -->
Let $h_a{}^\rho$ convert to an upper coordinate component, $v^\rho=h_b{}^\rho v^b$, and let $e_\rho{}^a$ be the inverse. Let $\Gamma^\rho{}_{\mu a}$ be the affine connection with upper output $\rho$, field slot $\mu$ and derivative slot $a$. The frame-compatibility equation differentiates $h_b{}^\rho$, and the upper-vector law has the free index $\rho$ on both sides (L-D14, L-D15).
$$
\begin{aligned}
0&=d_a h_b{}^\rho-C_{ba}{}^c h_c{}^\rho+\Gamma^\rho{}_{\mu a}h_b{}^\mu,\\
D_a v^\rho &= d_a v^\rho+\Gamma^\rho{}_{\mu a}v^\mu.
\end{aligned}
$$
The printed derivative in (4-37) uses $h_a{}^\rho$. The printed left side of (4-38) instead uses $v^\mu$ (L-D14, L-D15).

### Reference frame change

<!-- CLAIMS: C-030 -->
For four coordinate labels $\mu,\nu,\rho,\alpha,\beta,\gamma,\kappa=0,\dots,3$, let $d_\mu$ be smooth, independent directional derivatives. Their bracket is $[d_\mu,d_\nu]=Y_{\mu\nu}{}^\rho d_\rho$. A local nonsingular array $G^\mu{}_\nu$ transforms the reference vectors as $h'_a{}^\mu=G^\mu{}_\nu h_a{}^\nu$ in Eq. (4-40), where $a$ is a frame label. Write $H^\alpha{}_\mu$ for the inverse array. Then $d'_\mu=H^\alpha{}_\mu d_\alpha$. All repeated labels are summed.

<!-- CLAIMS: C-031 -->
Expand the bracket of the two transformed derivative operators with the product rule. In the terms differentiating $H$, use $d_\alpha H=-H(d_\alpha G)H$. Changing to the new derivative basis gives (L-D37)
$$
Y'_{\mu\nu}{}^\rho
=H^\alpha{}_\mu H^\beta{}_\nu
\left[G^\rho{}_\gamma Y_{\alpha\beta}{}^\gamma
-(d_\alpha G^\rho{}_\beta-d_\beta G^\rho{}_\alpha)\right].
$$
The additional term cancels under the curl condition in (4-41). The two witnesses check a determinant-one shear with vanishing curl and a determinant-one shear with nonzero curl (L-D37).

<!-- CLAIMS: C-032 -->
In a commuting coordinate basis $d_\alpha=\partial/\partial x^\alpha$. Restrict the transformation to a local Jacobian $G^\rho{}_\alpha=\partial y^\rho/\partial x^\alpha$ for new coordinates $y^\rho$ given by a $C^2$ local diffeomorphism. These mixed partials commute. The determinant-one condition in Lord’s $\mathrm{SL}(4,\mathbb R)$ still selects only a subset of the nonsingular Jacobians. A general local affine connection can be transformed using any nonsingular Jacobian. The program checks use the determinant-one example $y^1=x^1+(x^0)^2$ with the other three coordinates fixed (L-D37, L-D38).

### Affine law and torsion

<!-- CLAIMS: C-033 -->
Use the affine connection $\Gamma_{\alpha\beta}{}^\gamma$ with its field slot first, so $D_\beta v^\gamma=\partial_\beta v^\gamma+\Gamma_{\alpha\beta}{}^\gamma v^\alpha$ for an upper vector $v^\alpha$. Require $D'_\nu v'^\rho=H^\beta{}_\nu G^\rho{}_\gamma D_\beta v^\gamma$ with $v'^\rho=G^\rho{}_\gamma v^\gamma$. Differentiating $v'=Gv$ and moving the derivative of $G$ to the other side gives the same law as (4-42) (L-D38).
$$
\Gamma'_{\mu\nu}{}^\rho
=H^\beta{}_\nu\left[
H^\alpha{}_\mu G^\rho{}_\gamma\Gamma_{\alpha\beta}{}^\gamma
+G^\rho{}_\alpha\partial_\beta H^\alpha{}_\mu
\right].
$$
The inhomogeneous term has symmetric lower slots for a coordinate change because $H^\alpha{}_\mu=\partial x^\alpha/\partial y^\mu$. Thus Lord’s torsion $T_{\mu\nu}{}^\rho=\Gamma_{\mu\nu}{}^\rho-\Gamma_{\nu\mu}{}^\rho$ gets only the homogeneous tensor term. The exact shear checks include a nonzero derivative of $H$ and a nonzero old connection (L-D38).

### Conventions and torsion

<!-- CLAIMS: C-034 -->
For spacetime labels $\mu,\nu,\rho,\sigma,\alpha,\beta,\lambda$ from 0 through 3, work in a coordinate basis with commuting partial derivatives $\partial_\mu$. Write $\Gamma_{\rho\mu}{}^\sigma$ for the affine connection with the differentiated field slot first. For a covector $v_\rho$ use $D_\mu v_\rho=\partial_\mu v_\rho-\Gamma_{\rho\mu}{}^\sigma v_\sigma$. Indices are moved with the metric $g_{\mu\nu}$ and its inverse $g^{\mu\nu}$. All repeated labels run over the full range. This note uses these conventions when comparing with (4-43)–(4-48).

<!-- CLAIMS: C-035 -->
Set $T_{\mu\nu}{}^\sigma=\Gamma_{\mu\nu}{}^\sigma-\Gamma_{\nu\mu}{}^\sigma$, with the last index lowered by $g_{\sigma\rho}$. From $D_\mu g_{\rho\sigma}=0$, add $\partial_\nu g_{\mu\sigma}$ and $\partial_\mu g_{\nu\sigma}$ and subtract $\partial_\sigma g_{\mu\nu}$. Rearranging the resulting connection terms gives the symmetric part
$$
\Gamma_{(\mu\nu)}{}^\rho =
\tfrac12 g^{\rho\sigma}\big(\partial_\nu g_{\mu\sigma}
 +\partial_\mu g_{\nu\sigma}-\partial_\sigma g_{\mu\nu}
 +T_{\nu\sigma\mu}+T_{\mu\sigma\nu}\big).
$$
Parentheses on the two labels denote the average of the two orders. The antisymmetric part is $T_{\mu\nu}{}^\rho/2$. The torsionful metric split and the chosen sign agree with Lord (4-43) and (4-44) (L-D29). Tensoriality under coordinate change needs its own check.

### Covector commutator

<!-- CLAIMS: C-036 -->
On a first derivative $w_{\rho\nu}=D_\nu v_\rho$, the second derivative is $\partial_\mu w_{\rho\nu}-\Gamma_{\rho\mu}{}^\lambda w_{\lambda\nu}-\Gamma_{\nu\mu}{}^\lambda w_{\rho\lambda}$. Antisymmetrizing with the order $\mu,\nu$ fixed gives
$$
[D_\mu,D_\nu]v_\rho=R_{\mu\nu\rho}{}^\sigma v_\sigma
 +T_{\mu\nu}{}^\sigma D_\sigma v_\rho ,
$$
where the curvature coefficient is
$$
R_{\mu\nu\rho}{}^\sigma
=\partial_\nu\Gamma_{\rho\mu}{}^\sigma
 -\partial_\mu\Gamma_{\rho\nu}{}^\sigma
 +\Gamma_{\rho\mu}{}^\lambda\Gamma_{\lambda\nu}{}^\sigma
 -\Gamma_{\rho\nu}{}^\lambda\Gamma_{\lambda\mu}{}^\sigma .
$$
The last term of the second derivative accounts for $T_{\mu\nu}{}^\sigma D_\sigma v_\rho$. Both torsion and curvature terms contribute in the exact witnesses for (4-45) and (4-46) (L-D30).

### Spinor commutator and corrected normalization

<!-- CLAIMS: C-037 -->
Let $\psi$ be a four-component spinor and $\mathcal A_\mu$ its spin connection. Use $D_\mu\psi=(\partial_\mu-\mathcal A_\mu)\psi$. Let $\gamma^\alpha$ be Dirac matrices with $\{\gamma^\alpha,\gamma^\beta\}=2g^{\alpha\beta}\mathbf 1$, $\gamma_\alpha=g_{\alpha\beta}\gamma^\beta$, and $\gamma^{\alpha\beta}=[\gamma^\alpha,\gamma^\beta]/2$. For endomorphisms the spin connection acts as $-[\mathcal A_\mu,\cdot]$. A compatible connection makes $D_\mu\gamma_\rho=0$, with both the endomorphism and lower covector slot differentiated (L-D31).

<!-- CLAIMS: C-038 -->
Apply the commutator to the compatible $\gamma_\rho$. The spin curvature $\mathcal F_{\mu\nu}=\partial_\nu\mathcal A_\mu-\partial_\mu\mathcal A_\nu+[\mathcal A_\mu,\mathcal A_\nu]$ then satisfies $[\mathcal F_{\mu\nu},\gamma_\rho]+R_{\mu\nu\rho}{}^\sigma\gamma_\sigma=0$. Lower the last curvature label as $R_{\mu\nu\alpha\beta}=g_{\beta\sigma}R_{\mu\nu\alpha}{}^\sigma$. Since $Dg=0$, the commutator acting on the two metric slots gives $R_{\mu\nu\alpha\beta}+R_{\mu\nu\beta\alpha}=0$. The ordinary Clifford commutator $[\gamma^{\alpha\beta},\gamma_\rho]=2(\delta^\beta_\rho\gamma^\alpha-\delta^\alpha_\rho\gamma^\beta)$ means that the full contraction of $R_{\mu\nu\alpha\beta}\gamma^{\alpha\beta}$ with $\gamma_\rho$ in the commutator gives $-4R_{\mu\nu\rho}{}^\sigma\gamma_\sigma$. For a bivector spin connection the resulting coefficient is one quarter (L-D10, L-D31).
$$
\mathcal F_{\mu\nu}=\tfrac14 R_{\mu\nu\alpha\beta}\gamma^{\alpha\beta}.
$$

<!-- CLAIMS: C-039 -->
The half printed in (4-48) gives twice the spin curvature with the stated full ordered sum and bivector definition. With one summand for each $\alpha<\beta$ the coefficient is one half. In (4-47) use the same corrected curvature and the torsion term from the derivative slot (L-D31, L-D32).
$$
[D_\mu,D_\nu]\psi =
\tfrac14 R_{\mu\nu\alpha\beta}\gamma^{\alpha\beta}\psi
 +T_{\mu\nu}{}^\sigma D_\sigma\psi .
$$

### Conventions

<!-- CLAIMS: C-040 -->
Use commuting coordinate derivatives $\partial_\mu$ in four dimensions. Let $\Gamma_{\rho\mu}{}^\sigma$ be an affine connection with the covector field slot $\rho$ first. Its covector derivative is $(D_\mu v)_\rho=\partial_\mu v_\rho-\Gamma_{\rho\mu}{}^\sigma v_\sigma$. Write $T_{\mu\nu}{}^\sigma=\Gamma_{\mu\nu}{}^\sigma-\Gamma_{\nu\mu}{}^\sigma$ for Lord’s torsion. Repeated indices run from 0 through 3. Write $\sum_{\rm cyc}$ for the sum over $(\lambda,\mu,\nu)$, $(\mu,\nu,\lambda)$, and $(\nu,\lambda,\mu)$.

<!-- CLAIMS: C-041 -->
Let $A_\mu$ be the matrix with entries $(A_\mu)_\rho{}^\sigma=-\Gamma_{\rho\mu}{}^\sigma$. Its curvature matrix $R_{\mu\nu}$ has entries $R_{\mu\nu\rho}{}^\sigma$ and equals $\partial_\mu A_\nu-\partial_\nu A_\mu+[A_\mu,A_\nu]$. The bracket of two matrices or operators is $[X,Y]=XY-YX$. This identifies the curvature in Lord’s Eq. (4-46) (L-D30, L-D35).

### Operator Jacobi and differential identity

<!-- CLAIMS: C-042 -->
Apply the Jacobi identity to the operators $\partial_\lambda+A_\lambda$ on covectors. Their nested cyclic commutator gives
$$
\sum_{\rm cyc}\big(\partial_\lambda R_{\mu\nu}+[A_\lambda,R_{\mu\nu}]\big)=0 .
$$
The outer operator acts on the covector produced by the inner bracket with the two labels of that bracket held fixed. This is the operator identity of (4-49) (L-D35).

<!-- CLAIMS: C-043 -->
The tensor derivative $D_\lambda R_{\mu\nu}$ adds $-\Gamma_{\mu\lambda}{}^\alpha R_{\alpha\nu}-\Gamma_{\nu\lambda}{}^\alpha R_{\mu\alpha}$ for the first two slots. In the cyclic sum these terms combine into the torsion coefficient. This gives the sign printed in (4-50) (L-D35).
$$
\sum_{\rm cyc}D_\lambda R_{\mu\nu\rho}{}^\sigma
=-\sum_{\rm cyc}T_{\lambda\mu}{}^\alpha R_{\nu\alpha\rho}{}^\sigma .
$$

### Algebraic identity and correction

<!-- CLAIMS: C-044 -->
Cyclically sum the curvature in its first three slots. The derivative terms give $\sum_{\rm cyc}\partial_\lambda T_{\mu\nu}{}^\sigma$. The quadratic connection terms give $\sum_{\rm cyc}\Gamma_{\alpha\lambda}{}^\sigma T_{\mu\nu}{}^\alpha$. These give the first two terms of the tensor derivative of $T_{\mu\nu}{}^\sigma$. The connection terms on its two lower slots sum to $\sum_{\rm cyc}T_{\lambda\mu}{}^\alpha T_{\alpha\nu}{}^\sigma$ within that derivative. Moving these terms to the curvature identity yields (L-D36)
$$
\sum_{\rm cyc}R_{\lambda\mu\nu}{}^\sigma
=\sum_{\rm cyc}\left(D_\lambda T_{\mu\nu}{}^\sigma
 +T_{\lambda\mu}{}^\alpha T_{\nu\alpha}{}^\sigma\right).
$$
Both signs on the right are reversed relative to the printing of (4-51), using Lord’s torsion and curvature definitions. The checks use nonzero cyclic curvature so they distinguish the two overall signs (L-D36).

## Bargmann–Wigner fields and the weak-coupling path

### Massless spin two and its tensor version

<!-- CLAIMS: C-045 -->
Use a totally symmetric positive-chirality spinor $\phi_{ABCD}$ with two values for each active index $A,B,C,D$. In the stated chiral basis these are the two entries on which $\gamma^5=i\gamma^0\gamma^1\gamma^2\gamma^3$ is positive. Let $C_{\rm D}=i\gamma^2\gamma^0$ and let $B_{ab}^{AB}$ be the positive-chirality block of $C_{\rm D}\gamma_{ab}$, with the frame pair lowered using $\eta$. Lord’s tensor construction yields the real tensor up to the constant scale
$$
A_{abcd}=\operatorname{Re}\big(\phi_{ABCD}B_{ab}^{AB}B_{cd}^{CD}\big).
$$
The checks confirm pair symmetry, zero metric trace, the algebraic cyclic identity, and ten independent real tensor components (L-D48).

<!-- CLAIMS: C-046 -->
At a point represent the covariant derivative part of a first jet of the Weyl field by four copies of its five complex components, for forty real inputs. The residual maps are the spinor contraction $(\gamma^a)_{\dot A}{}^E D_a\phi_{EBCD}$ with $\dot A$ an opposite-chirality output index, the tensor divergence $D^aA_{abcd}$, and the cyclic derivative $D_a A_{bcde}+D_b A_{cade}+D_c A_{abde}$. Here $D$ is the appropriate spin or tensor derivative and $e$ is a frame label. The first-jet calculation applies where the spin and frame derivative preserve the intertwining matrices, so their compatible derivatives pass through the spin-to-tensor map. Each map has rank sixteen and the stacked map has the same rank. All three kernels therefore agree on this first-jet space. This is the check of the correspondence in (4-26)–(4-28) (L-D48).

### Massless spin one

<!-- CLAIMS: C-047 -->
For a symmetric positive-chirality rank-two field $\phi_{AB}$ use the real two-form $f_{ab}=\operatorname{Re}(\phi_{AB}B_{ab}^{AB})$ up to scale. The covariant derivative part of the first jet now has twenty-four real inputs. The spinor residual has rank eight. The real divergence $D^a f_{ab}$ and the cyclic derivative $D_a f_{bc}+D_b f_{ca}+D_c f_{ab}$ each have rank four. Their stacked residual has rank eight. Adding the spinor residual as a third block still gives rank eight, establishing equality of the two kernels. Equation (4-29) is the cyclic-derivative part of the massless spin-one tensor system (L-D49).

<!-- CLAIMS: C-048 -->
The checks are local algebraic equivalences of operator residuals. They leave global solutions, boundary conditions, and Lord’s nonlinear sourced field equations outside this calculation.

### Real-coordinate mass shell, Eqs. (1-18), (4-11), and (5-1)

<!-- CLAIMS: C-049 -->
Use real Lorentzian coordinates $x^\mu$, with $\eta_{\mu\nu}=\operatorname{diag}(1,-1,-1,-1)$ and $i^2=-1$. Greek coordinate and Latin frame indices run from 0 to 3. Write $I_4$ for the identity and $\{\gamma^\mu,\gamma^\nu\}=2\eta^{\mu\nu}I_4$ in the flat frame. Lord’s Eq. (5-1) is the coordinate form of his covariant Bargmann–Wigner equation. The conversion uses $\gamma^\mu=h_a{}^\mu\gamma^a$ and $D_a=h_a{}^\mu D_\mu$, where $h_a{}^\mu$ is the inverse tetrad. In the prescribed limit of coupling $q\to0$, $h_a{}^\mu\to\delta_a{}^\mu$ and the spin connection tends to zero provided its auxiliary coefficient stays finite. The massive rank-two residual was tested with the connection acting once on each spinor slot (L-D34, L-D45, L-D51).

<!-- CLAIMS: C-050 -->
Let $p_\mu$ be the real Fourier covector, $p^2=\eta^{\mu\nu}p_\mu p_\nu$, and $\slashed p=\gamma^\mu p_\mu$. A component with dependence $\exp(-ip_\mu x^\mu)$ has derivative $-ip_\mu$. Let $m_{\rm L}$ be the coefficient on the right of the printed equation $\gamma^\mu\partial_\mu\psi=m_{\rm L}\psi$ in the flat limit, with $\partial_\mu=\partial/\partial x^\mu$ and $\psi$ denoting the spinor on the first active slot. Because $\slashed p^2=p^2 I_4$, multiplying the residual $-i\slashed p-m_{\rm L}I_4$ by $-i\slashed p+m_{\rm L}I_4$ gives $-(p^2+m_{\rm L}^2)I_4$. A nonzero real-coordinate mode consequently requires $p^2=-m_{\rm L}^2$ (L-D59).

<!-- CLAIMS: C-051 -->
For the dark spinor with real physical mass $m_d$, use $(i\gamma^\mu\mathscr D_\mu-m_d I_4)\psi=0$, where $\mathscr D_\mu$ is the project’s spin and internal covariant derivative. Its flat, free mode has $p^2=m_d^2$. Translation from Lord’s literal flat residual to the project equation is $m_{\rm L}=-im_d$ followed by multiplying the equation by $i$. The massless spin-two analysis is independent of this factor (L-D59).

### Weak-coupling path, Eqs. (5-3) to (5-7)

<!-- CLAIMS: C-052 -->
Keep $b_a{}^\rho$ fixed in $h_a{}^\rho=\delta_a{}^\rho+q b_a{}^\rho$. This profile uses a different symbol from $a_{abc}$. Use the special frame with constant $\gamma^a$ and set $d_a=h_a{}^\mu\partial_\mu$. Writing $g=e\eta e^{\mathsf T}$ and $P_{\rho\sigma}=e_\rho{}^a b_a{}^\lambda g_{\lambda\sigma}$, the precise variations and mixed connection are (L-D33, L-D34)
$$
\begin{aligned}
\delta h_a{}^\rho&=\delta q\,b_a{}^\rho,\qquad
\delta g_{\rho\sigma}=-\delta q\,(P_{\rho\sigma}+P_{\sigma\rho}),\\
h_b{}^\sigma\Gamma^\rho{}_{\sigma\mu}
&=q\left(2e_\mu{}^a a_{ab}{}^c h_c{}^\rho-\partial_\mu b_b{}^\rho\right).
\end{aligned}
$$
The halves printed for frame and metric variation in (5-4) and (5-5) do not follow from the fixed profile in (5-3). If $g_{\rho\sigma}=\eta_{\rho\sigma}+q A_{\rho\sigma}$ as in (5-6), then $A_{\rho\sigma}$ tends to $-(P_{\rho\sigma}+P_{\sigma\rho})$ evaluated at $q=0$. The mixed formula corrects the factors in (5-7). These changes apply to the stipulated weak-coupling path before field equations are imposed (L-D33, L-D34).

### Torsion-free rescaled connection

<!-- CLAIMS: C-053 -->
Let $\mu,\nu,\rho,\sigma,\lambda,a$ run from 0 through 3, summing repeated upper and lower labels. Use $\eta=\operatorname{diag}(1,-1,-1,-1)$. Let $q$ denote Lord’s constant coupling $g$, reserving $g_{\mu\nu}$ for the metric and $g^{\mu\nu}$ for its inverse. Write $g_{\mu\nu}=\eta_{\mu\nu}+qH_{\mu\nu}$ as in (5-6), with $H$ held finite as $q\to0$. This $H_{\mu\nu}$ is the metric perturbation denoted by $A_{\mu\nu}$ in the preceding subsection. Write $\Gamma^\rho{}_{\mu\nu}$ with field slot $\mu$ and derivative slot $\nu$. For zero torsion and metric compatibility, let $\Gamma_{\mu\nu\rho}=g_{\rho\sigma}\Gamma^\sigma{}_{\mu\nu}=qB_{\mu\nu\rho}$. Since $\partial_\mu g_{\nu\rho}=q\partial_\mu H_{\nu\rho}$, the metric-compatibility equation gives (5-11)–(5-12) directly (L-D57)
$$
B_{\mu\nu\rho}=\tfrac12(\partial_\nu H_{\rho\mu}+\partial_\mu H_{\nu\rho}-\partial_\rho H_{\mu\nu}).
$$
Here $\partial_\mu$ denotes the coordinate derivative.

<!-- CLAIMS: C-054 -->
Let $R_{\mu\nu\rho}{}^\sigma$ be the coefficient of $v_\sigma$ in the commutator $[\nabla_\mu,\nabla_\nu]v_\rho$ on a covector $v$ for the stated metric connection. With $B_{\mu\nu}{}^\sigma=g^{\sigma\lambda}B_{\mu\nu\lambda}$, the rescaled curvature $2R/q$ for $q\ne0$ obeys (5-13)–(5-14) (L-D57)
$$
\frac{2}{q}R_{\mu\nu\rho}{}^\sigma
=2(\partial_\nu B_{\rho\mu}{}^\sigma-\partial_\mu B_{\rho\nu}{}^\sigma)
 +2q(B_{\rho\mu}{}^\lambda B_{\lambda\nu}{}^\sigma-B_{\rho\nu}{}^\lambda B_{\lambda\mu}{}^\sigma).
$$
The derivative acts on the inverse metric in each raised $B$. The finite witness has a nonzero quadratic term.

### Correction with the ordered bivector normalization

<!-- CLAIMS: C-055 -->
Use the fixed frame profile $h_a{}^\rho=\delta_a{}^\rho+qb_a{}^\rho$, where $\delta_a{}^\rho$ is the identity at $q=0$. Use the full ordered bivector expansion $\mathcal A_a=(q/2)a_{abc}\gamma^{bc}$ for the spin connection, with $\gamma^{bc}=[\gamma^b,\gamma^c]/2$, $\{\gamma^b,\gamma^c\}=2\eta^{bc}\mathbf1_4$ for the constant Dirac matrices, and $a_{abc}=-a_{acb}$. In this paragraph $b,c$ as indices are frame labels from 0 to 3. At $q=0$ identify frame labels with coordinate labels and lower the profile with $\eta$, so $b_{\mu\nu}=\eta_{\nu\rho}b_\mu{}^\rho$. The metric slope is $H_{\mu\nu}\to-(b_{\mu\nu}+b_{\nu\mu})$. Let $e_\mu{}^a$ be the inverse frame, $\mathcal A_\nu=e_\nu{}^a\mathcal A_a$, and $\gamma^\rho=h_b{}^\rho\gamma^b$. Lord’s minus-connection derivative gives the curved Clifford compatibility identity
$$
\partial_\nu\gamma^\rho+\Gamma^\rho{}_{\mu\nu}\gamma^\mu-[\mathcal A_\nu,\gamma^\rho]=0.
$$
The commutator contributes $[\mathcal A_\nu,\gamma^\rho]=2q a_{\nu b c}\eta^{c\rho}\gamma^b$ at leading order. Together with $\partial_\nu\gamma^\rho=q(\partial_\nu b_b{}^\rho)\gamma^b$, the compatibility equation gives the limiting $B_{\mu\nu\rho}=2a_{\nu\mu\rho}-\partial_\nu b_{\mu\rho}$ (L-D33, L-D34).

<!-- CLAIMS: C-056 -->
For the weak-limit tensors, write the potential of (5-15) as $\mathcal P_{\nu\mu\rho}=\partial_\rho H_{\mu\nu}-\partial_\mu H_{\rho\nu}$ and set $C_{\mu\rho}=(b_{\rho\mu}-b_{\mu\rho})/2$. From (5-12), $\mathcal P_{\nu\mu\rho}=B_{\rho\nu\mu}-B_{\mu\nu\rho}$. Taking this difference of the two limiting connection components and using $a_{\nu\rho\mu}=-a_{\nu\mu\rho}$ gives (L-D58)
$$
\mathcal P_{\nu\mu\rho}=-4a_{\nu\mu\rho}-2\partial_\nu C_{\mu\rho}.
$$
The printed $2a_{\nu\mu\rho}+\partial_\nu C_{\mu\rho}$ is $-\mathcal P_{\nu\mu\rho}/2$ in these conventions. The gradient shift still drops out of the derivative curl in the first pair of the four-slot linear curvature, since coordinate partial derivatives commute. This establishes the correction with the fixed profile, lower-slot order and bivector convention stated above.

## Vacuum and sourced Einstein equations

### Vacuum tensor bridge, Eqs. (5-8)–(5-10) and (5-17)–(5-18)

<!-- CLAIMS: C-057 -->
Write $\nabla$ for the torsion-free metric covariant derivative. For a two-form $f_{\mu\nu}=-f_{\nu\mu}$, let $\sum_{\rm cyc}$ sum cyclic permutations of $(\mu,\nu,\rho)$. The two connection insertions in $\sum_{\rm cyc}\nabla_\mu f_{\nu\rho}$ cancel by the symmetry of the two lower connection indices. Lord’s Eq. (5-10) writes $f_{\mu\nu}=\partial_\nu V_\mu-\partial_\mu V_\nu$ for a local covector potential $V_\mu$. Its cyclic derivative vanishes by commutation of partial derivatives. The code takes the opposite overall sign of $f$, which gives the same closure identity after $V\mapsto -V$ (L-D60).

<!-- CLAIMS: C-058 -->
Let $A_{\mu\nu\rho\sigma}$ be the real Weyl tensor representation of a symmetric four-index chiral spinor, formed by taking the real part of its chiral tensor image. Lord’s Eq. (5-18) selects the upper Weyl block in his $\gamma^5$ convention. In (1-13) he uses $-i\gamma^0\gamma^1\gamma^2\gamma^3$, whereas the supplied M31 basis uses $+i$ times that product and puts the corresponding spin block below. The block exchange conjugates these chirality projectors. With compatible derivatives, the spinor residual equals the tensor constraints in kernel on first jets, including the cyclic form in (5-8). This uses a local pointwise equivalence of differential constraints (L-D48, L-S08).

<!-- CLAIMS: C-059 -->
In the vacuum ansatz write $A_{\mu\nu\rho\sigma}=2R_{\mu\nu\rho\sigma}/q$ for $q\ne0$, where $R$ is Lord’s all-lowered torsion-free curvature. The curvature obeys the cyclic derivative identity by the differential Bianchi identity. The Weyl representation also requires $g^{\rho\sigma}A_{\rho\mu\nu\sigma}=0$, where $g^{\rho\sigma}$ is the inverse spacetime metric. The ansatz therefore forces Lord’s Ricci contraction $g^{\rho\sigma}R_{\rho\mu\nu\sigma}$ to vanish as in (5-17). Pair symmetry and ordinary cyclic curvature symmetry permit nonzero Ricci and cannot substitute for the Weyl trace condition. (L-D35, L-D36, L-D48, L-D61).

<!-- CLAIMS: C-060 -->
A microscopic derivation of the vacuum curvature identification and a vacuum action are **NOT COMPUTED** here.

### Torsion-free conventions

<!-- CLAIMS: C-061 -->
Use a torsion-free metric connection $\nabla$ with metric $g_{\mu\nu}$, inverse $g^{\mu\nu}$, and spacetime labels $\mu,\nu,\rho,\sigma,\lambda$ from 0 to 3. The project upper-vector convention is $[\nabla_\mu,\nabla_\nu]v^\rho=R_{\rm P}{}^\rho{}_{\sigma\mu\nu}v^\sigma$. Lord’s lower-vector commutator defines $R^{\rm L}_{\mu\nu\rho}{}^\sigma$ by its action on a covector. Lower the final label to define $\mathcal R^{\rm L}_{\mu\nu\rho\sigma}$. For a torsion-free metric connection the all-lowered tensor equals the project Riemann tensor in the same four-slot order, since the covector curvature is the negative dual of the upper-vector curvature and the metric tensor has pair exchange symmetry. The Ricci contractions are different (L-D30, L-D53).
$$
R^{\rm L}_{\mu\nu}=g^{\rho\sigma}\mathcal R^{\rm L}_{\rho\mu\nu\sigma},
\qquad
R^{\rm P}_{\mu\nu}=g^{\rho\sigma}\mathcal R^{\rm L}_{\rho\mu\sigma\nu}
=-R^{\rm L}_{\mu\nu}.
$$

### Corrected source insertion, Eq. (5-21)

<!-- CLAIMS: C-062 -->
Write $q_{\rm L}\ne0$ for Lord’s coupling, $j_{\mu\nu}$ for his symmetric source tensor, and $j=g^{\mu\nu}j_{\mu\nu}$ for its trace. For a symmetric tensor $s_{\mu\nu}$ define the four-slot product
$$
K(g,s)_{\mu\nu\rho\sigma}
=g_{\mu\rho}s_{\nu\sigma}-g_{\nu\rho}s_{\mu\sigma}
 +g_{\nu\sigma}s_{\mu\rho}-g_{\mu\sigma}s_{\nu\rho}.
$$
Lord’s rescaled curvature is $B_{\mu\nu\rho\sigma}=2\mathcal R^{\rm L}_{\mu\nu\rho\sigma}/q_{\rm L}$. The checked sourced ansatz uses $B=A+q_{\rm L}K(g,j)$, where $A$ has Weyl symmetries and zero Ricci trace. In (5-21) the final term prints $-g_{\nu\sigma}j_{\nu\rho}$. The corrected $-g_{\mu\sigma}j_{\nu\rho}$ supplies its free $\mu$ label and restores antisymmetry in $\rho,\sigma$. Taking the Ricci trace now yields $g^{\rho\sigma}B_{\rho\mu\nu\sigma}=-q_{\rm L}(2j_{\mu\nu}+g_{\mu\nu}j)$ as in (5-22) (L-D52).

<!-- CLAIMS: C-063 -->
In four dimensions $R^{\rm L}_{\mu\nu}=-q_{\rm L}^2(j_{\mu\nu}+\tfrac12g_{\mu\nu}j)$ and $R_{\rm L}=g^{\mu\nu}R^{\rm L}_{\mu\nu}=-3q_{\rm L}^2j$. Define $G^{\rm L}_{\mu\nu}=R^{\rm L}_{\mu\nu}-g_{\mu\nu}R_{\rm L}/2$. Thus $G^{\rm L}_{\mu\nu}=-q_{\rm L}^2(j_{\mu\nu}-g_{\mu\nu}j)$. In the project convention $G^{\rm P}_{\mu\nu}=-G^{\rm L}_{\mu\nu}$. Matching the project equation $G^{\rm P}_{\mu\nu}=8\pi G_N T_{\mu\nu}$ for Newton’s constant $G_N$ and selected source $T_{\mu\nu}$ would use $q_{\rm L}^2(j_{\mu\nu}-g_{\mu\nu}j)=8\pi G_N T_{\mu\nu}$. This is the normalization of the proposed identification, and a renormalized quantum expectation of $T_{\mu\nu}$ is **NOT COMPUTED** (L-D53).

### Differential identity and Weyl subtraction

<!-- CLAIMS: C-064 -->
The contracted Bianchi identity in Lord’s convention is $\nabla^\mu\mathcal R^{\rm L}_{\mu\nu\rho\sigma}=\nabla_\sigma R^{\rm L}_{\rho\nu}-\nabla_\rho R^{\rm L}_{\sigma\nu}$. The Einstein tensor divergence gives $\nabla^\mu j_{\mu\nu}=\partial_\nu j$. Using this condition and differentiating the corrected $K(g,j)$ yields $\nabla^\mu A_{\mu\nu\rho\sigma}=q_{\rm L}(\nabla_\rho j_{\sigma\nu}-\nabla_\sigma j_{\rho\nu})$. These are the scoped checks of (5-25)–(5-27) (L-D54, L-D55).

<!-- CLAIMS: C-065 -->
Solving the trace equations for $j_{\mu\nu}$ and substituting into $A=B-q_{\rm L}K(g,j)$ gives $A=2C_{\rm Weyl}/q_{\rm L}$ with
$$
(C_{\rm Weyl})_{\mu\nu\rho\sigma}=
\mathcal R^{\rm L}_{\mu\nu\rho\sigma}
+\tfrac12 K(g,R^{\rm L}_{\alpha\beta})_{\mu\nu\rho\sigma}
-\tfrac16 R_{\rm L}(g_{\mu\rho}g_{\nu\sigma}-g_{\mu\sigma}g_{\nu\rho}).
$$
Here the second argument denotes the Lord Ricci tensor. This reproduces the Weyl subtraction in (5-28)–(5-29) after correcting (5-21) (L-D53).

### Current conservation, Eq. (5-30)

<!-- CLAIMS: C-066 -->
Here abbreviate $\mathcal R^{\rm L}$ by $R$, $C_{\rm Weyl}$ by $W$, and $q_{\rm L}$ by $q$. The contracted Bianchi identity gives $\nabla^\mu j_{\mu\nu}=\partial_\nu j$. Subtraction of the traces gives $A=2W/q$. The three-slot current is $J_{\nu\rho\sigma}=\nabla_\rho j_{\sigma\nu}-\nabla_\sigma j_{\rho\nu}=(2/q^2)\nabla^\mu W_{\mu\nu\rho\sigma}$. Equation (5-30) follows from $\nabla^\nu\nabla^\mu W_{\mu\nu\rho\sigma}=0$ (L-D53, L-D54, L-D55, L-D56).

<!-- CLAIMS: C-067 -->
Antisymmetrize the derivative slots and apply the curvature commutator to the four lower slots of $W$. The first two contractions vanish by Ricci symmetry. The last two give the antisymmetric part in $\rho,\sigma$ of $R_{\mu\nu\rho\lambda}W^{\mu\nu}{}_\sigma{}^\lambda$. Write $R=W+K(g,H)$ with $H_{\mu\nu}=-R^{\rm L}_{\mu\nu}/2+g_{\mu\nu}R_{\rm L}/12$. The contribution quadratic in $W$ is a symmetric contraction. The $K(g,H)$ contribution reduces by trace-freeness to $2H^{\nu\lambda}W_{\rho\nu\sigma\lambda}$, symmetric by pair exchange. The checks use two nonzero Weyl-plus-Ricci examples per implementation and a mismatched pair as a control (L-D56).

## The dark Dirac coupling and two spacetime examples

### Conventions and coupling

<!-- CLAIMS: C-068 -->
Take metric signature $(+---)$ and zero torsion. Let $e^a{}_\mu$ be an orthonormal coframe, which expresses local Minkowski axes in coordinate components, and let $e_a{}^\mu$ be its inverse. Greek indices label coordinates and Latin $a,b$ label local axes. The constant local matrices obey $\{\gamma^a,\gamma^b\}=2\eta^{ab}I_4$. Set $\gamma^\mu=e_a{}^\mu\gamma^a$, $\gamma^{ab}=[\gamma^a,\gamma^b]/2$, and $\gamma^{\mu\nu}=[\gamma^\mu,\gamma^\nu]/2$. The local spin connection in the plus-connection convention is $\Omega_\mu=\omega_{\mu ab}\gamma^{ab}/4$, where the vector connection $\omega_{\mu ab}$ is antisymmetric in $a,b$. This is the torsion-free convention used below (L-D01, L-D10, L-D20).

<!-- CLAIMS: C-069 -->
The internal gauge field is the matrix $A_\mu=A_\mu^I T_I$ in the compact adjoint, with Hermitian generators $T_I$ and coupling $g_d$. The spin and internal actions commute by construction. The dark-spinor derivative is
$$
\mathscr D_\mu=\partial_\mu+\Omega_\mu-i g_d A_\mu .
$$
For $\Psi'=SU\Psi$, a point-dependent Lorentz spin transformation $S$ and an internal transformation $U$, product differentiation gives $\Omega'_\mu=S\Omega_\mu S^{-1}-(\partial_\mu S)S^{-1}$ and $A'_\mu=UA_\mu U^{-1}-i(\partial_\mu U)U^{-1}/g_d$. It follows that $\mathscr D'_\mu\Psi'=SU\mathscr D_\mu\Psi$. In a common spin basis Lord’s connection is $\mathcal A_\mu=-\Omega_\mu$. If $\mathcal A_\mu$ is given in Lord’s original block order and the dark field is in the M31 block order, use $\Omega_\mu=-P\mathcal A_\mu P$ (L-D07).

### Squaring the operator

<!-- CLAIMS: C-070 -->
Use the curvature convention $[\nabla_\mu,\nabla_\nu]v^\rho=R^\rho{}_{\sigma\mu\nu}v^\sigma$ on an upper vector, with Ricci tensor $R_{\sigma\nu}=R^\rho{}_{\sigma\rho\nu}$ and scalar $R=g^{\sigma\nu}R_{\sigma\nu}$. The metric connection is denoted $\Gamma^\lambda{}_{\mu\nu}$. Its curvature in the local axes is $R_{ab\mu\nu}=e_a{}^\rho e_b{}^\sigma g_{\rho\lambda}R^\lambda{}_{\sigma\mu\nu}$. For the internal field set $F_{\mu\nu}=\partial_\mu A_\nu-\partial_\nu A_\mu-i g_d[A_\mu,A_\nu]$. In these conventions the spin and internal curvatures contribute
$$
[\mathscr D_\mu,\mathscr D_\nu]
=\tfrac14 R_{ab\mu\nu}\gamma^{ab}-i g_d F_{\mu\nu}.
$$
The spin coefficient follows from the bivector realization of the local Lorentz algebra. The gauge coefficient follows by expanding the two products of $\partial-i g_d A$ (L-D10, L-D23).

<!-- CLAIMS: C-071 -->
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

### FLRW example

<!-- CLAIMS: C-072 -->
Let $t$ be cosmic time, $\mathbf x$ the coordinates of flat spatial slices, and $a(t)>0$ their scale factor. Use $ds^2=dt^2-a(t)^2d\mathbf x^2$ with coframe $(dt,a\,dx^1,a\,dx^2,a\,dx^3)$. Let $H=\dot a/a$. The tetrad compatibility equation gives $\omega_{j0i}=\dot a\,\delta_{ji}$. The connection term in $\slashed{\mathscr D}$ follows because each spatial direction contributes $\dot a\,\gamma^0/(2a)$. With zero background dark gauge field the operator is (L-D20)
$$
\slashed{\mathscr D}=
\gamma^0(\partial_t+3H/2)+a^{-1}\sum_{i=1}^3\gamma^i\partial_i .
$$

### Exterior Schwarzschild example

<!-- CLAIMS: C-073 -->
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

### Spinor field equation and Hilbert tensor

<!-- CLAIMS: C-074 -->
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

<!-- CLAIMS: C-075 -->
In the symmetric tetrad variation, $\delta\gamma^\mu=\delta g^{\mu\nu}\gamma_\nu/2$. Variation of the connection in the Hermitian kinetic term contracts $\delta\omega_{\mu ab}$ with the completely antisymmetric three-gamma tensor. At a point in an orthonormal frame, write $s_{ab}=\delta g_{ab}/2$ for a symmetric covariant metric perturbation. The derivative contribution is $\delta\omega_{cab}=\nabla_b s_{ac}-\nabla_a s_{bc}$. Each term has zero antisymmetric projection on $c,a,b$ because $s_{ac}=s_{ca}$, and the explicit spinor insertion cancels (L-D27 in two languages).

<!-- CLAIMS: C-076 -->
Use $T_{\mu\nu}=2(\sqrt{-g})^{-1}\delta S_{\rm matter}/\delta g^{\mu\nu}$. In this variation hold the spinors and internal connection fixed as independent fields. Varying the inverse tetrad in the kinetic contraction gives the two symmetrized terms, and varying $\sqrt{-g}$ gives the last term. The resulting spinor tensor is
$$
T^{(\Psi)}_{\mu\nu}=\frac i4
\left(\bar\Psi\gamma_\mu\overleftrightarrow{\mathscr D}_\nu\Psi
     +\bar\Psi\gamma_\nu\overleftrightarrow{\mathscr D}_\mu\Psi\right)
-g_{\mu\nu}\mathcal L_\Psi .
$$
The local potential is included through $\mathcal L_\Psi$. A renormalized quantum expectation of this tensor is **NOT COMPUTED**. The cancellation of the connection variation needed in the formula is L-D27.

### Assumed canonical condensate source

<!-- CLAIMS: C-077 -->
Let $\Delta$ be a model complex scalar for the composite channel and $U(\Delta,\Delta^*)$ its assumed real effective potential. Take $\mathcal L_\Delta=g^{\mu\nu}\partial_\mu\Delta^*\partial_\nu\Delta-U$. Varying the symmetric inverse metric in the kinetic term and the volume factor gives (L-D28)
$$
T^{(\Delta)}_{\mu\nu}
=\partial_\mu\Delta^*\partial_\nu\Delta+\partial_\nu\Delta^*\partial_\mu\Delta
-g_{\mu\nu}\mathcal L_\Delta .
$$
The two stress tensors refer to the microscopic and effective descriptions, respectively. Adding the complete microscopic source and a condensate source for those same degrees of freedom would require a matching prescription. Its computation is outside this result.

### Einstein and homogeneous field equations

<!-- CLAIMS: C-078 -->
With action $S_{\rm grav}=-(16\pi G_N)^{-1}\int d^4x\,\sqrt{-g}\,R$ in this curvature and stress convention, the metric equation is $G_{\mu\nu}=8\pi G_N T_{\mu\nu}$. Here $G_N$ is Newton's constant and $T_{\mu\nu}$ is the source in the selected description. In the spatially flat geometry $ds^2=dt^2-a(t)^2d\mathbf x^2$, define $H=\dot a/a$. Equation L-D24 verifies $G_{00}=3H^2$ and $G_{ij}=-(2a\ddot a+\dot a^2)\delta_{ij}$. For a homogeneous and isotropic total source with density $\rho$ and pressure $p$, these give
$$
3H^2=8\pi G_N\rho,\qquad
2\dot H+3H^2=-8\pi G_N p.
$$

<!-- CLAIMS: C-079 -->
For a homogeneous canonical $\Delta(t)$ the field equation and stress components are (L-D26, L-D28)
$$
\begin{aligned}
0&=\ddot\Delta+3H\dot\Delta+\partial_{\Delta^*}U,\\
\rho_\Delta&=|\dot\Delta|^2+U,\qquad p_\Delta=|\dot\Delta|^2-U.
\end{aligned}
$$
Write $\Delta=u+iw$ with real $u,w$ so that $\partial_{\Delta^*}=(\partial_u+i\partial_w)/2$. Direct differentiation gives $\dot\rho_\Delta+3H(\rho_\Delta+p_\Delta)=2\operatorname{Re}(\dot\Delta^*(\ddot\Delta+3H\dot\Delta+\partial_{\Delta^*}U))$. Both programs check that identity (L-D26). A time-independent stationary field with positive $U$ therefore has $p_\Delta=-\rho_\Delta$ in this assumed description. Neither the normalization of $U$ nor the physical phase or cosmological history has been calculated.

### Static check

<!-- CLAIMS: C-080 -->
For $f=1-2M/r$ and $r>2M$, the diagonal Schwarzschild metric with entries $(f,-1/f,-r^2,-r^2\sin^2\theta)$ has zero Einstein tensor in the specified convention (L-D25 in two languages). It is a vacuum example, which may be used as an exterior background for a test spinor. A self-gravitating static solution of the coupled dark-spinor equations remains **NOT COMPUTED**.

## What the gravitational calculation establishes

<!-- CLAIMS: C-081 -->
The spin and internal factors of the proposed dark model commute in the assumed representation. Lord’s Lorentz connection can therefore supply the spin part of the covariant derivative, and the compact adjoint supplies the internal part. The torsion-free Hilbert tensors are classical or assumed-effective sources. A calculation of the renormalized quantum source, propagating torsion, gravitational pairing, and a stable dynamical reduction of the full noncompact gauge sector is **NOT COMPUTED** here.

<!-- CLAIMS: C-082 -->
The files lord_section4_status.csv and lord_section5_status.csv give equation-by-equation results. The accompanying provenance gives their publication history, the source identifiers, and the calculation inventory.
