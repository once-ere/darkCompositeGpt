# Damping removal for the fluctuating SL2 Lorentz density

## Finite lattice and variables

<!-- CLAIMS: C-001 -->
Take a finite lattice with $N_{\rm e}>0$ links, one chosen orientation per link. Each link $\ell$ carries a matrix $V_\ell$ in $\mathrm{SL}(2,\mathbb C)$, the complex two-by-two matrices with determinant one. The Lorentz representation $L(V_\ell)$ preserves the Minkowski form $\eta=\operatorname{diag}(1,-1,-1,-1)$ and the future direction. Integrate the coframe at every site. A coframe $e_x$ is an invertible real matrix whose columns convert coordinate components to Lorentz-frame components. Impose positive determinant and a future timelike time column. Restrict the coordinate metric $g_x=e_x^{\mathsf T}\eta e_x$ to a compact domain of positive coframe measure, with determinant magnitude and time-column length bounded away from zero. Matter is absent from this pure Lorentz calculation (DS-G97f, DS-G97k, DS-G97m).

<!-- CLAIMS: C-002 -->
Use local time gauge, which aligns every coframe's unit time column with $u_0=(1,0,0,0)$. Divide out the noncompact time-column orbits. The residual rotations form a compact group with Haar measure of mass one. The remaining coframe coordinates are bounded because the time component of spatial column $j$ is $g_{x,0j}/\sqrt{g_{x,00}}$ and its squared spatial length is $g_{x,0j}^2/g_{x,00}-g_{x,jj}$, for $j\in\{1,2,3\}$. Denote the resulting finite positive coframe measure by $d\nu_E$, with mass $C_E$. The coordinate $\cosh r_\ell=u_0^{\mathsf T}\eta L(V_\ell)u_0$ defines the nonnegative link boost rapidity $r_\ell$. Haar measure is the group-invariant measure. Normalize the link Haar measure $dH$ to have angular factors of mass one and radial density $\sinh^2 r\,dr$. The remaining compact gauge quotient can be implemented by pushing forward the product measure to the space $X$ of rotation orbits. The coframe restriction and bounded rapidities give compact subsets of $X$ (DS-G97d, DS-G97f, DS-G97m).

## Limit on compactly supported observables

<!-- CLAIMS: C-003 -->
Let $S(E,V)$ be the continuous, real, residual-rotation-invariant Lorentz lattice action, with $E$ denoting all coframes and $V$ all links. In particular it may contain interacting plaquette products and coframe-dependent coefficients. For damping $\epsilon>0$, define the complex density on the quotient by
$$
d\mu_\epsilon=
e^{iS(E,V)-\epsilon\sum_\ell\cosh r_\ell}\,
d\nu_E\prod_\ell dH(V_\ell).
$$
The action is a function of the quotient coordinates, so the same phase multiplies the push-forward positive measure. For any complex continuous observable $f$ of compact support on $X$, one can therefore pass to the pointwise limit $\epsilon\to0^+$ inside the integral by bounded convergence on that support. More explicitly, if $r_\ell\le R$ on the support, the damping error in the integral is at most $\epsilon N_{\rm e}\cosh R$ times the integral of $\lvert f\rvert$ against the undamped positive product density. The result is a locally finite complex density, meaning its absolute mass is finite on every compact set. This removes the damping for these tests with all the links and coframes integrated (DS-G97m).

## Obstruction to a nonzero finite complex measure

<!-- CLAIMS: C-004 -->
For a complex density its total variation is the positive measure obtained by taking its absolute value. Let $\|\mu_\epsilon\|_{\rm TV}$ denote its total mass. Since $S$ is real and invariant, taking the modulus removes only the phase, including after the compact quotient. In particular the total variation separates even when the action couples links and coframes. With
$$
J_\epsilon=\int_0^\infty \sinh^2 r\,e^{-\epsilon\cosh r}\,dr,
\qquad
\|\mu_\epsilon\|_{\rm TV}=C_E J_\epsilon^{N_{\rm e}},
$$
the change of variable $y=\epsilon\cosh r$ yields
$$
\epsilon^2J_\epsilon=\int_\epsilon^\infty
 \sqrt{y^2-\epsilon^2}\,e^{-y}\,dy\ \longrightarrow\ 1,
$$
by comparison with the integrable function $y e^{-y}$. The formula $J_\epsilon=K_1(\epsilon)/\epsilon$ uses the modified Bessel function of the second kind of order one. Thus $\|\mu_\epsilon\|_{\rm TV}$ grows as $C_E\epsilon^{-2N_{\rm e}}$ (DS-G97d, DS-G97m).

<!-- CLAIMS: C-005 -->
Suppose that multiplying the entire density by a complex scalar $a_\epsilon$ gave a finite complex measure limit against every function in $C_0(X)$, the continuous functions vanishing at infinity with the supremum norm. The uniform boundedness principle, which bounds the operator norms of a pointwise bounded family of continuous linear functionals on a Banach space, requires bounded variation norms along each sequence $\epsilon\downarrow0$. These norms are the supremum over tests of norm at most one. Consequently $|a_\epsilon|=O(\epsilon^{2N_{\rm e}})$ along that sequence. The compact-test limit of $a_\epsilon\mu_\epsilon$ is then zero. Continuous compactly supported functions determine a finite measure, so any such finite limit must be zero. The argument also applies to a partition-function normalization wherever it is defined. It leaves open convergence restricted to other specified observable classes or using subtractions that change the density (DS-G97m).

## Absolute mass in the tail

<!-- CLAIMS: C-006 -->
Under the probability obtained by dividing the absolute density by its total mass, the variables $y_\ell=\epsilon\cosh r_\ell$ are independent with density proportional to $\sqrt{y_\ell^2-\epsilon^2}\,e^{-y_\ell}$ on $y_\ell\ge\epsilon$. Each converges in integrated absolute difference to the probability density $y e^{-y}$ on $y>0$. For $y\ge0$ the limiting probability that all $y_\ell\le y$ is $[1-(1+y)e^{-y}]^{N_{\rm e}}$. For seven links its value at $y=4$ is about $0.510520$. For any fixed cap $R$, the fraction of absolute mass with all $r_\ell\le R$ is $(J_{\epsilon,R}/J_\epsilon)^{N_{\rm e}}$, where $J_{\epsilon,R}$ is the integral defining $J_\epsilon$ stopped at $R$. For seven links and $R=2$ this fraction approaches zero with leading power $\epsilon^{14}$, since $J_{\epsilon,2}\to\sinh(4)/4-1>0$. The figure compares both tests (DS-G97m).

<!-- CLAIMS: C-007 -->
The limit of correlations of unbounded-support observables after oscillatory normalization, the infinite-volume limit, and the interacting quantum continuum limit are NOT COMPUTED here.
