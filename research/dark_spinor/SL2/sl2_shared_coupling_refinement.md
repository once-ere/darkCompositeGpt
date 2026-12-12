# Incompatible bare coupling requirements for two SL2 projections

## The shared-coupling test

<!-- CLAIMS: C-001 -->
Use a four-dimensional periodic lattice of spacing $h=1/n$ with $n\ge4$. A time-gauge coframe is $E=\bigl(\begin{smallmatrix}s&\beta^{\mathsf T}\\0&B\end{smallmatrix}\bigr)$ with $s>0$ and $\det B>0$. Sample independently with density proportional to $s^3e^{-\delta_h\|E\|^2/2}$ in these entries. Sample the oriented links independently with probability proportional to $e^{-\epsilon_h\cosh r}$ times Haar measure on $\mathrm{SL}(2,\mathbb C)$, where $r$ is rapidity. Let $Z_h$ be the normalized expectation of the pure lattice phase $e^{iS_h}$, with curvature coefficient $h^2/(2\kappa_h)$ and any real coframe-only cosmological term. Here $\delta_h,\epsilon_h>0$ both tend to zero and $\kappa_h>0$ is the bare gravitational coupling (DS-G97u, DS-G98t, DS-B99w).

<!-- CLAIMS: C-002 -->
Separately use the flat, neutral torsion singlet saddle with the same bare coefficient $\kappa_h$. Three internal Dirac components and the projected pseudoscalar coupling $\kappa_h/16$ give the nonzero gap equation for mass magnitude $\Delta_h$ and Pauli–Villars mass $\Lambda_{\psi,h}$ with weights $(1,-2,1)$ and mass shifts $j\Lambda_{\psi,h}^2$. The fermion regulator is removed by $\Lambda_{\psi,h}\to\infty$ (DS-B99m, DS-B99w).

<!-- CLAIMS: C-003 -->
$$
 1=g_h F(y_h),\qquad
 g_h=\frac{3\kappa_h\Lambda_{\psi,h}^2}{32\pi^2},\qquad
 y_h=\frac{\Delta_h^2}{\Lambda_{\psi,h}^2},\qquad
 F(y)=\int_0^1\!\!\int_0^1\frac{da\,db}{y+a+b}.
$$

<!-- CLAIMS: C-004 -->
The integral equals $y\log y-2(y+1)\log(y+1)+(y+2)\log(y+2)$, with $y\log y=0$ at zero. This follows by integrating the second derivative of $y\log y$ over two unit differences. It is decreasing from $2\log2$ to zero. Thus a gap $\Delta_h$ tending to a fixed positive finite mass while $\Lambda_{\psi,h}\to\infty$ requires $\kappa_h\Lambda_{\psi,h}^2\to16\pi^2/(3\log2)$ and hence $\kappa_h\to0$. Conversely if $g_h\to\infty$, convexity of the reciprocal and the mean $\mathbb E(a+b)=1$ give $F(y)\ge1/(y+1)$ and $F(y)\le1/y$. The unique nonzero root lies between $g_h-1$ and $g_h$. Therefore $\Delta_h/(\sqrt{\kappa_h}\Lambda_{\psi,h}^2)\to\sqrt{3/(32\pi^2)}$ when $g_h\to\infty$ (DS-B99m, DS-B99w).

## A necessary condition from the normalized gauge phase

<!-- CLAIMS: C-005 -->
Rescale every coframe by $\sqrt{\delta_h}$ and every Lorentz matrix by $\epsilon_h$. The coframe law then has positive density near the identity independent of both cutoffs. Every curvature monomial contains a degree-two coframe coefficient and four Lorentz matrices, so its coefficient in rescaled variables is $t_h=h^2/(2\kappa_h\delta_h\epsilon_h^4)$. Select time links whose anchors lie four lattice steps apart on a periodic interior grid, so they have disjoint incident neighborhoods. There are at least $c_0h^{-4}$ selected links at fine spacing for some $c_0>0$. Condition on all other links and all coframes. Each selected link then contributes an independent conditional phase factor, with the cosmological term and other faces contributing a phase of modulus one (DS-G97u, DS-G98t, DS-B99w).

<!-- CLAIMS: C-006 -->
For a uniform contraction estimate, use the radial coordinate $y=\epsilon_h\cosh r$, whose density converges to $ye^{-y}$. In the time–direction-one block, the limiting scaled boosts are $yQ_\pm$ with $Q_\pm=\bigl(\begin{smallmatrix}1&\pm1\\\pm1&1\end{smallmatrix}\bigr)$. At the selected link choose the aligned positive boost angles, and in one target face at its anchor take the three other oriented matrices to have aligned positive boosts with $y=1$. In each other incident face arrange two consecutive spectator matrices with opposite boost signs. Its limiting product vanishes because $Q_+Q_-=0$. The assignments do not conflict since the incident faces share no other link at sufficiently fine spacing. At unit rescaled coframes the target face contributes the sum of the two time–space entries, giving the limiting phase $16y$ (DS-G97u, DS-B99w).

<!-- CLAIMS: C-007 -->
A fixed neighborhood of this configuration of the spectator inputs has probability bounded below, independent of small $\epsilon_h$ and $\delta_h$. On a selected angular neighborhood and $1\le y\le2$, the conditional phase has derivative in $y$ bounded away from zero, with uniformly bounded first and second derivatives. For small $t$ the identity $1-|\mathbb E e^{itF}|^2=\mathbb E[1-\cos(t(F-F'))]$, with $F'$ an independent copy, bounds the modulus loss below by a constant times $t^2$: restrict to two disjoint radial subintervals and close aligned angles. On any compact interval of $|t|$ bounded away from zero the conditional characteristic modulus is strictly less than one, uniformly by continuity and compactness. At large $|t|$, integration by parts on the selected radial interval and angular neighborhood bounds its contribution by $O(1/|t|)$, while the rest has probability less than one by a fixed amount. The conditional modulus is therefore at most $1-c_1\min(t^2,1)$ on the spectator event for some $c_1>0$. Outside the event it is bounded by one. Take the product after conditional integration and average over the independent disjoint spectator neighborhoods. For some constant $c>0$, this gives (DS-G97u, DS-B99w).

<!-- CLAIMS: C-008 -->
$$
 |Z_h|\le \exp\!\left[-c\,\min\!\left(
  \frac{1}{4\kappa_h^2\delta_h^2\epsilon_h^8},\,h^{-4}\right)\right].
$$

<!-- CLAIMS: C-009 -->
In particular if $\kappa_h\delta_h\epsilon_h^4\to0$, the phase normalization collapses. No sequence with a finite nonzero limiting gap in the projected equation can have uniformly bounded variation of the normalized full phase measures: holding the gap forces $\kappa_h\to0$, and where $Z_h\ne0$ their variation is $1/|Z_h|$. Conversely any sequence with the normalized phase measures defined and their variation bounded has $\kappa_h\delta_h\epsilon_h^4$ bounded away from zero, hence $\kappa_h\to\infty$. The singlet saddle on that sequence has $\Delta_h/\Lambda_{\psi,h}\to\infty$. The latter is a root of the regulated projection above its regulator scale, where this approximation supplies no finite physical mass prediction (DS-G97u, DS-G98t, DS-B99m, DS-B99w).

## Numerical example and scope

<!-- CLAIMS: C-010 -->
Set $\delta_h=\epsilon_h=h$, $\Lambda_{\psi,h}=1/h$, and choose the phase tuning $\kappa_h=32/h^5$. At $n=256$ the two computations give the projected root $\Delta_h/\Lambda_{\psi,h}\simeq1.4799622345\cdot10^8$. Holding the gap at $1/2$ instead would require $\kappa_h\simeq0.00115879966$ at that spacing. Rust integrates the positive double integral and bisects the gap. Wolfram solves the independent analytic logarithmic expression at high precision. Both check the limiting boost products in the phase witness (DS-B99w).

<!-- CLAIMS: C-011 -->
![Bare coupling sequences for the two separate matching conditions (DS-B99w).](sl2_shared_coupling_refinement_figure.pdf)

<!-- CLAIMS: C-012 -->
This incompatibility pertains to the positively normalized pure gauge and coframe phase paired with the flat torsion singlet gap and a single shared bare parameter. A dressed microscopic coframe, gauge and matter law could alter the gap equation or its coupling matching. The test leaves those dynamics and independent renormalization conditions open (DS-B99w).
