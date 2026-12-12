# A finite part for the noncompact one-boost integral

## The family of tests

<!-- CLAIMS: C-001 -->
Use the single-root lattice Einstein–Cartan phase from DS-G98m. After integrating the coframe shift, a Gaussian factor $\delta_\tau(G)=(2\pi\tau)^{-3/2}\exp(-|G|^2/(2\tau))$ approximates the constraint $G=0$. Here $\tau>0$ is the variance in the three shift coordinates. The spatial coframe shape $B$ is a real three-by-three matrix of unit Frobenius norm with $\det B>0$. Its columns are $B_i$. For the three timelike faces let $\rho_i$ be the spatial rotation vectors of their Lorentz matrices. Then $G_j=\sum_{i,k}\epsilon_{ijk}\rho_i\cdot B_k$, with $\epsilon_{123}=1$ (DS-G98m).

<!-- CLAIMS: C-002 -->
Allow the first face to have rapidity $r$ and set $C=\cosh r$, $t=C^{-1}$. In the boost times rotation decomposition let $n$ be the unit boost direction, $m=R^{\mathsf T}n$ for the spatial rotation $R$, and $a=n\times m$. Then $\rho_1=Ca+\rho(R)-a$ and the boost contribution to the spatial-scale phase is $\sqrt{C^2-1}(B_2\times B_3)\cdot(n+m)$. Keep all other link variables in compact sets. Assume $|a|$ and the sum of the squared projections of $\rho_2,\rho_3$ onto $a^\perp$ are bounded below by positive constants. Use smooth tests in $t$ through $t=0$ with compact support in an open shape coordinate chart away from $\det B=0$. Smear lapse and spatial size over compact positive intervals. Also multiply the test by a smooth function $\zeta(G)$ of bounded support near zero. The variable $t=0$ represents infinite rapidity (DS-G98m, DS-G98n).

## A density smooth at the end of the boost range

<!-- CLAIMS: C-003 -->
The map $\widetilde G_t=(G_1,tG_2,tG_3)$ extends smoothly to $t=0$. Its derivative restricted to the tangent space of the shape sphere at a point of its kernel has rank three under the preceding lower bounds. Indeed $\widetilde G_0$ has a row involving only $\rho_2,\rho_3$ and two rows imposing $a\cdot B_2=a\cdot B_3=0$. The first row is independent of the other two under the projection assumption. The radial vector at a shape with $\widetilde G_0(B)=0$ lies in the kernel as well, so restriction to the tangent space preserves the rank. Choose a sufficiently small chart around such a shape. With remaining shape coordinates denoted by $z$, the implicit function theorem gives a smooth solution $B=B(t,g,z)$ to $\widetilde G_t(B)=(g_1,tg_2,tg_3)$, where $g$ ranges in the small support of $\zeta$ (DS-G98n).

<!-- CLAIMS: C-004 -->
At $t=0$, $B_2$ and $B_3$ lie in $a^\perp$ for all these $g$. Since $a\cdot(n+m)=0$, the function $(B_2\times B_3)\cdot(n+m)$ vanishes there. Dividing it by $t$ gives a smooth function by integrating its $t$ derivative along the segment from zero to $t$. Multiplication by $\sqrt{1-t^2}$ then gives a smooth extension of the boost phase. Changing variables from $\widetilde G_t$ to $g$ contributes $t^2$ to the shape integral. The radial Haar factor $\sqrt{C^2-1}\,dC$ therefore leaves the factor $\sqrt{1-t^2}\,dC/C$. For $C\ge C_0>1$ sufficiently large, absorb this square root, the smooth phase and densities, and the compact spectator and chart integrals into $f(t,g)$ (DS-G98n).

## Subtracting before removing both cutoffs

<!-- CLAIMS: C-005 -->
Define $F_\tau(t)=\int_{\mathbb R^3}\delta_\tau(g)\zeta(g)f(t,g)\,d^3g$ and $F_0(t)=\zeta(0)f(t,0)$. For the link regulator choose $R(u)=e^{-u}$, $e^{-u^2}$, or $\mathbf 1_{\{0\le u<1\}}$, and set $H_R(\epsilon)=\int_{C_0}^{\infty}R(\epsilon C)\,dC/C$. The regulated pairing is $\int_{C_0}^{\infty}R(\epsilon C)F_\tau(C^{-1})\,dC/C$. A finite part means the limit after subtracting the reference pairing $F_\tau(0)H_R(\epsilon)$ (DS-G98n).

<!-- CLAIMS: C-006 -->
The uniform bound on $\partial_t(\zeta f)$ gives $|F_\tau(C^{-1})-F_\tau(0)|\le M/C$ with $M$ independent of the two cutoffs. The Gaussian concentrates at $g=0$ and $R(\epsilon C)\to1$ at each finite $C$. Dominated convergence gives the same limit along every joint path $\epsilon,\tau\to0$ (DS-G98n).

<!-- CLAIMS: C-007 -->
$$
\int_{C_0}^{\infty}\big[F_0(C^{-1})-F_0(0)\big]\frac{dC}{C}.
$$


<!-- CLAIMS: C-008 -->
This equality concerns the three regulators with their entire reference integrals subtracted. Subtracting only $\log(1/\epsilon)$ times the boundary coefficient retains a regulator-dependent constant. In fact putting $u=\epsilon C$ and separating at $u=1$ gives $H_R(\epsilon)=\log(1/\epsilon)-\log C_0+k_R+o(1)$, where $k_R=\int_0^1(R(u)-1)\,du/u+\int_1^\infty R(u)\,du/u$. For the hard cutoff $k_R=0$. If $R(u)=e^{-u^q}$, substituting $u^q$ gives $k_R=k_{\exp}/q$ (DS-G98n).

## A replay and a path-dependent alternative

<!-- CLAIMS: C-009 -->
At the frozen angular example in DS-G98m omit the remaining phases and the factor $\zeta$, and use the entire positive-orientation region of the shape sphere. Write $L=\pi^3/(2\sqrt2)$. In this example $F_0(t)/L=\sqrt{1-t^2}/(1+2t+2t^2)$. The rapidity range starts at $C_0=1$. The square root at $t=1$ is integrable, and the difference divided by $t$ is bounded at zero. The benchmark finite part is $L\int_0^1[\sqrt{1-t^2}/(1+2t+2t^2)-1]\,dt/t\simeq-14.99580665$. The two programs integrate the subtracted expression and compare the three regulators (DS-G98m, DS-G98n).

<!-- CLAIMS: C-010 -->
Here the full-sphere density at fixed shift value is proportional to $(1-g^{\mathsf T}(M M^{\mathsf T})^{-1}g)_+^2$, where $M$ is the linear shape-to-shift matrix and $x_+=\max(x,0)$. The map $B\mapsto -B$ exchanges the two orientations and sends $g$ to $-g$. Thus integrating either orientation against the even Gaussian gives half of the full-sphere pairing. At infinite rapidity the first Gram eigenvalue is $2$ and the other two diverge. Consequently $F_\tau(0)/L=\mathbb E[(1-Y^2/2)_+^2]$ for a centered normal variable $Y$ of variance $\tau$. Its second and fourth moments give $F_\tau(0)/L=1-\tau+3\tau^2/4+O(e^{-k/\tau})$ for some $k>0$. The remainder is bounded by a Gaussian tail past $|Y|=\sqrt2$. For finite $t$ set $d(t)=t^2/(1+2t+2t^2)$. The expectation defining $F_\tau(t)/F_0(t)$ has the additional term $-d(t)(Y_2^2+Y_3^2)$ inside the positive part, with $Y_2,Y_3$ independent copies of $Y$. The function $u\mapsto(1-u)_+^2$ is Lipschitz on $u\ge0$, with constant two. Since $F_0(t)-L=O(t)$ and $d(t)=O(t^2)$ at zero, the subtracted benchmark integrand has an integrable uniform bound even without the chart restriction. In this benchmark, replacing $F_\tau(0)$ by $L$ in the subtraction shifts the joint limit by $-L\lambda$ on paths with $\tau\log(1/\epsilon)\to\lambda\ge0$ finite. Thus the coefficient at nonzero $\tau$ matters even though it has a unique limit (DS-G98l, DS-G98n).

<!-- CLAIMS: C-011 -->
![Three choices of link cutoff approach the same paired finite part after subtracting their reference integrals (DS-G98n).](sl2_boost_tail_finite_part_figure.pdf)

<!-- CLAIMS: C-012 -->
The finite part defines a distribution on the stated test space. Its subtraction vanishes on tests supported at finite rapidity away from $t=0$. It need not give a nonnegative real part for a nonnegative test. Take a shape and angle test with a positive real boundary density, using sufficiently small positive lapse and radius intervals as in DS-G98m. Multiply by a smooth function of $t/\eta$ equal to one for $0\le t\le\eta$ and zero for $t\ge2\eta$. In the finite-part integral the real boundary density is subtracted over $2\eta\le t\le 1/C_0$, giving a negative term growing as $\log(1/\eta)$. The integral over $0<t<2\eta$ stays bounded by smoothness and the fixed ratio of the two transition points. The argument uses the single-root phase and a generic angular chart. Neighboring roots, angular degeneracies, and the all-link interacting limit require further estimates (DS-G98n).
