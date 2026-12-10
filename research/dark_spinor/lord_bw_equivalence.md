# Lord’s Weyl generators and Bargmann–Wigner equations

## Weyl generators and massive rank-two test

<!-- CLAIMS: C-001 -->
Use signature $(+---)$, four-component Dirac matrices $\gamma^a$ with anticommutator $2\eta^{ab}I_4$, and their chiral Weyl blocks $\sigma^a$ and $\bar\sigma^a$. Here $a,b,c,d$ run over the four frame axes. A Clifford bivector is $\gamma^{ab}=[\gamma^a,\gamma^b]/2$. The infinitesimal generator $\gamma^{ab}/2$ has upper block $(\sigma^a\bar\sigma^b-\sigma^b\bar\sigma^a)/4$. Its vector action by commutator is $[\gamma^{ab}/2,\gamma_c]=\delta^b_c\gamma^a-\delta^a_c\gamma^b$. These relations verify the $1/4$ in Lord’s (4-9), including a varying Weyl basis (L-D50).

<!-- CLAIMS: C-002 -->
The rank-two Bargmann–Wigner field is a symmetric matrix $\Psi$ of two lower Dirac indices. Equation (4-11) acts with $\gamma^a d_a$ on its first index, with right side $m\Psi$. A first jet specifies a field value and all its derivatives at a point. In the massive witness a nonzero symmetric $\Psi$ and its derivatives satisfy that equation in the initial frame. After the local spin and frame transformation, the bare derivative gives a nonzero residual. Replacing it by $D_a\Psi=d_a\Psi-\mathcal A_a\Psi-\Psi\mathcal A_a^{\mathsf T}$, where $\mathcal A_a$ is the corrected spin connection, cancels the residual. The witness checks (4-11)–(4-14) as an operator and pointwise equation comparison (L-D45, L-D51).

## Massless spin two and its tensor version

<!-- CLAIMS: C-003 -->
Use a totally symmetric positive-chirality spinor $\phi_{ABCD}$ with two values for each active index $A,B,C,D$. In the stated chiral basis these are the two entries on which $\gamma^5=i\gamma^0\gamma^1\gamma^2\gamma^3$ is positive. Let $C_{\rm D}=i\gamma^2\gamma^0$ and let $B_{ab}^{AB}$ be the positive-chirality block of $C_{\rm D}\gamma_{ab}$, with the frame pair lowered using $\eta$. Lord’s tensor construction yields the real tensor up to the constant scale
$$
A_{abcd}=\operatorname{Re}\big(\phi_{ABCD}B_{ab}^{AB}B_{cd}^{CD}\big).
$$
The checks confirm pair symmetry, zero metric trace, the algebraic cyclic identity, and ten independent real tensor components (L-D48).

<!-- CLAIMS: C-004 -->
At a point represent the covariant derivative part of a first jet of the Weyl field by four copies of its five complex components, for forty real inputs. The residual maps are the spinor contraction $(\gamma^a)_{\dot A}{}^E D_a\phi_{EBCD}$ with $\dot A$ an opposite-chirality output index, the tensor divergence $D^aA_{abcd}$, and the cyclic derivative $D_a A_{bcde}+D_b A_{cade}+D_c A_{abde}$. Here $D$ is the appropriate spin or tensor derivative and $e$ is a frame label. The first-jet calculation applies where the spin and frame derivative preserve the intertwining matrices, so their compatible derivatives pass through the spin-to-tensor map. Each map has rank sixteen and the stacked map has the same rank. All three kernels therefore agree on this first-jet space. This is the check of the correspondence in (4-26)–(4-28) (L-D48).

## Massless spin one

<!-- CLAIMS: C-005 -->
For a symmetric positive-chirality rank-two field $\phi_{AB}$ use the real two-form $f_{ab}=\operatorname{Re}(\phi_{AB}B_{ab}^{AB})$ up to scale. The covariant derivative part of the first jet now has twenty-four real inputs. The spinor residual has rank eight. The real divergence $D^a f_{ab}$ and the cyclic derivative $D_a f_{bc}+D_b f_{ca}+D_c f_{ab}$ each have rank four. Their stacked residual has rank eight. Adding the spinor residual as a third block still gives rank eight, establishing equality of the two kernels. Equation (4-29) is the cyclic-derivative part of the massless spin-one tensor system (L-D49).

<!-- CLAIMS: C-006 -->
The checks are local algebraic equivalences of operator residuals. They leave global solutions, boundary conditions, and Lord’s nonlinear sourced field equations outside this calculation.
