# Coframe marginals and plaquette holonomies in the all-link SL2 limit

## The normalized complex expectation

<!-- CLAIMS: C-001 -->
Use a periodic four-dimensional unit lattice with spacing $h=1/N$ for integer $N\ge4$. At each site $x$, use the real time-gauge coframe $E_x=\bigl(\begin{smallmatrix}1+u_0&\boldsymbol\beta^{\mathsf T}\\0&I_3+C\end{smallmatrix}\bigr)$, with the thirteen coordinates in $u_0$, $\boldsymbol\beta$ and $C$ independently uniform on $[-1/10,1/10]$. Integrate every fine link against Haar measure on $\mathrm{SL}(2,\mathbb C)$ times $e^{-\epsilon\cosh r}$, divided by its positive mass. Here $r$ is the link's nonnegative boost rapidity. Let $\mathbb P_h$ be the product probability of all coframes and links, and $\mathbb E_h$ its expectation. Choose $\epsilon=\epsilon_h\to0$ and a bare gravitational coupling $\kappa_h=\bar\kappa\epsilon_h^{-4}$ for fixed $\bar\kappa>0$ (DS-G97s).

<!-- CLAIMS: C-002 -->
The Einstein–Cartan phase $S_h=h^2\sum_x \epsilon_h^4Y_x/(2\bar\kappa)$ uses all six plaquettes rooted at each site. For clarity, each face contribution to $Y_x$ is a contraction of $L(P)^0_i+L(P)^i_0$ and $L(P)^i_j-L(P)^j_i$ with corresponding signed complementary minors of $E_x$. Here $L(P)$ is the Lorentz image of the oriented product $P$ of the four face links, and $i,j$ refer to spatial frame directions. Define $Z_h=\mathbb E_h e^{iS_h}$ and the complex measure $d\mu_h=e^{iS_h}d\mathbb P_h/Z_h$. Along this scaling $Z_h\to e^{-\sigma^2/2}>0$, where $\sigma^2$ is the limiting variance of the phase. Thus $\mu_h$ is defined for all sufficiently small $h$ (DS-G97s).

## The full coframe marginal

<!-- CLAIMS: C-003 -->
For a deterministic array $E=(E_x)_x$, let $V_h(E)$ be the conditional phase variance, $v_\epsilon(E_x)$ the single-site variance of $Y_x$, and $F_h(E)=\mathbb E_h[e^{iS_h}\mid E]$. The shared-link projection makes distinct roots uncorrelated conditional on every such array, so $V_h(E)=h^4\sum_x\epsilon_h^8 v_{\epsilon_h}(E_x)/(4\bar\kappa^2)$. The conditional phase mean is zero. The compact coframe support bounds the moments of each $\epsilon_h^4Y_x$ uniformly in the array. Each site shares links with a bounded number of other sites. Joint cumulants of independent groups vanish, so the cumulants of order $k\ge3$ of the conditional phase are $O(h^{2k-4})$, uniformly in the coframe array. Consequently
$$
 \sup_E\big|F_h(E)-\exp[-V_h(E)/2]\big|\longrightarrow 0.
$$
The supremum is over arrays in the compact coframe support. If the supremum stayed bounded away from zero, choose arrays along such a subsequence and then a further subsequence on which the bounded variances converge. On that subsequence the moments converge to the moments of a centered Gaussian of the limiting variance, including the deterministic distribution when the variance is zero. Its characteristic function at one converges to the stated exponential, a contradiction (DS-G97s, DS-G97t).

<!-- CLAIMS: C-004 -->
When the coframes are sampled, $V_h(E)$ is an average of $h^{-4}$ independent bounded variables. Its variance is $O(h^4)$, and its expectation tends to $\sigma^2$. It follows that $F_h(E)\to e^{-\sigma^2/2}$ in mean absolute difference. The coframe marginal of $\mu_h$ has density $F_h(E)/Z_h$ with respect to the coframe product law. The integral of the absolute difference of that density from one tends to zero. This establishes convergence in total variation to the prescribed coframe product law on the refining lattice, including for observables of the entire coframe array (DS-G97s, DS-G97t).

<!-- CLAIMS: C-005 -->
For any deterministic set $\mathcal L_h$ of fine links, remove the phase terms of all roots with a face using a link in $\mathcal L_h$. At most a fixed multiple of $|\mathcal L_h|$ roots are removed. Conditional on the coframes, the removed phase has mean zero and variance bounded by a constant times $h^4|\mathcal L_h|$. The inequality $|e^{ia}-e^{ib}|\le|a-b|$ bounds its effect on the expectation of any observable of absolute value at most one by $O(h^2\sqrt{|\mathcal L_h|})$. The retained phase is conditionally independent of the selected links. If $h^4|\mathcal L_h|\to0$, the joint marginal of all coframes and the selected links therefore approaches their product reference law in total variation. To see this, compare the phase-weighted and reference expectations by first deleting the phase terms, conditioning on $E$, and then bounding the resulting error in the coframe marginal by the preceding mean absolute difference (DS-G97s, DS-G97t).

## Escape of unscaled plaquette holonomies

<!-- CLAIMS: C-006 -->
Let $C_P=\cosh r_P$ for the product of the four links around an elementary plaquette. Under the reference law the four positive-oriented link inputs are independent, and inversion preserves the damped law. Each factor is invariant under independent left and right spatial rotations. If two radial cosines are $c,d$, their product has radial cosine $cd+\sqrt{c^2-1}\sqrt{d^2-1}\,X$, where $X$ is uniform on $[-1,1]$. At each multiplication the angle can be drawn independently conditional on the previous radial cosine, because the new link's rotation is independent Haar. The scaled one-link cosine $Y=\epsilon\cosh r$ has density proportional to $\sqrt{y^2-\epsilon^2}e^{-y}$ on $[\epsilon,\infty)$. At $\epsilon=0$ this becomes the gamma density $y e^{-y}$ on $y>0$. Composing the radial cosine formula three times gives convergence in distribution
$$
 \epsilon^4 C_P\ \Longrightarrow\ W=Y_1Y_2Y_3Y_4(1+X_1)(1+X_2)(1+X_3),
$$
with all seven factors independent, $Y_i$ having the gamma density just specified, and $X_j$ uniform on $[-1,1]$. One can see the scaling directly by multiplying each two-factor cosine formula by the corresponding power of $\epsilon$: every square root of a scaled cosine squared minus a positive power of $\epsilon$ converges to that scaled cosine. The exact moments are $\mathbb E W=16$ and $\mathbb E W^2=3072$. The expectations under the two measures differ by a quantity tending to zero for every bounded test, by the selected-link marginal result. The scaled distribution therefore converges against every bounded continuous test under $\mu_h$. These distribution and moment statements distinguish the limiting law from any assertion about convergence of unbounded tests under the complex measure (DS-G97m, DS-G97s, DS-G97t).

<!-- CLAIMS: C-007 -->
There is also a finite-$\epsilon$ bound for every $R\ge1$. Since the square-root coefficient is at most $cd$, the two-factor cosine is at least $cd\min(1,1+X)$. The damped density of $Y$ is its limiting gamma density multiplied by a nondecreasing weight and renormalized. The increasing weight has nonpositive covariance with the decreasing function $y^{-1/2}$. The damped inverse square-root moment is therefore at most $\Gamma(3/2)=\sqrt\pi/2$, where $\Gamma$ is the gamma function. Integrating the inverse square root of $\min(1,1+X)$ gives $3/2$. Markov's inequality applied to the product of these inverse square roots yields
$$
 \mathbb P_h(C_P\le R)\le \min\left(1,\frac{27\pi^2}{128}\epsilon_h^2\sqrt R\right).
$$
The total variation of the plaquette marginal of $\mu_h$ on that radial set is at most this bound divided by $|Z_h|$, since the phase has absolute value one. Every compact set of unscaled plaquette holonomies therefore carries vanishing total variation along the refinement. This particular limit leaves the prescribed coframe law unchanged in total variation and fails to produce a tight unscaled plaquette-holonomy marginal. A continuum limit defined by renormalized observables or different coupling scaling remains to be established (DS-G97s, DS-G97t).

<!-- CLAIMS: C-008 -->
![Radial cumulative probabilities and the compact-set bound.](sl2_holonomy_limit_figure.pdf)
