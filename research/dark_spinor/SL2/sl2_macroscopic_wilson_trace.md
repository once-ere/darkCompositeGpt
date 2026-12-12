# Wilson traces of fixed-size loops in the spacelike phase

## The loop and the reference law

<!-- CLAIMS: C-001 -->
Consider the four-dimensional periodic lattice on a unit torus with spacing $h$, spacelike-conditioned site coframes and independent damped $\mathrm{SL}(2,\mathbb C)$ links under the positive reference. Write $\delta_h$ and $\epsilon_h$ for the coframe and link damping parameters, which tend to zero. The complex ensemble multiplies the reference by $e^{iS_h}/Z_h$, where $S_h$ is the centered curvature and volume phase. Its curvature coupling is $\kappa_h=\bar\kappa/(\delta_h\epsilon_h^4)$ for fixed $\bar\kappa>0$, and its volume coupling obeys $h^2\zeta_h\to z\in\mathbb R$. The reference integral $Z_h=\mathbb E_0e^{iS_h}$ has a nonzero limit. A marginal on $m$ selected link coordinates differs from the reference by at most $C m h^2/|Z_h|$ in total variation, where total variation is the supremum of absolute expectation differences on functions bounded by one. Removing the site terms meeting those coordinates changes the phase by at most $C' m h^2$ in reference mean absolute value, and the remaining phase is independent of the selected coordinates. These facts give the marginal estimate (DS-B97b, DS-B97j).

<!-- CLAIMS: C-002 -->
Let a closed oriented lattice path use $n_h$ distinct underlying link variables, each once, with $n_h\to\infty$ and $h^2n_h\to0$. This includes lattice rectangles with fixed positive side lengths approximated on the lattice, for which $n_h=O(h^{-1})$. Write $P_h$ for the ordered product of oriented link matrices along the closed path. The inverse is used when a path reverses the stored orientation. Every frame transformation cancels between consecutive oriented links, leaving conjugation at the starting site, so the Wilson trace $\operatorname{tr}P_h$ is invariant (DS-B97l).

## Additive norm increments

<!-- CLAIMS: C-003 -->
For a single link of damping $\epsilon>0$, multiply its matrix by $\sqrt\epsilon$ and denote the result by $W$. The Cartan radial variable $Y_\epsilon=\epsilon\cosh r$ has density proportional to $e^{-y}\sqrt{y^2-\epsilon^2}$ for $y\ge\epsilon$. The squares of the two singular values of $W$ are $\lambda_\pm(y)=y\pm\sqrt{y^2-\epsilon^2}$. The distribution is invariant under compact $\mathrm{SU}(2)$ multiplication on the left and right, and the original link has the same distribution as its inverse. For any fixed unit vector $v\in\mathbb C^2$,
$$
X_\epsilon=\log\|Wv\|^2
 \ \stackrel{\mathrm{law}}{=}\ 
 \log\big(\lambda_+(Y_\epsilon)J+\lambda_-(Y_\epsilon)(1-J)\big),
$$
where $J$ is uniform on $[0,1]$ and independent of $Y_\epsilon$. This follows because the right compact factor rotates $v$ to a uniform unit vector and its first squared coordinate is uniform. Denote the mean and variance of $X_\epsilon$ by $\mu_\epsilon$ and $\sigma_\epsilon^2$ (DS-B97l).

<!-- CLAIMS: C-004 -->
Apply the scaled matrices one by one to a fixed unit vector and normalize the output after each multiplication. Under the positive reference, the log of the squared norm of the product applied to that vector is a sum of $n_h$ independent $X_{\epsilon_h}$ variables. At each step the input unit vector depends on earlier factors, and conditional on those factors the next norm increment has the same law as for a fixed unit vector. This proves the independence of the increments as well as their common law (DS-B97l).

<!-- CLAIMS: C-005 -->
The argument of the logarithm lies between $Y_\epsilon J$ and $2Y_\epsilon$. For sufficiently small $\epsilon$, the normalized radial density is bounded by a constant times $ye^{-y}$, so the third absolute log moments are uniformly bounded using the separate integrability of $|\log y|^3$ and $|\log J|^3$. Dominated convergence gives limiting first and second moments. Indeed the limiting $Y$ has density $y e^{-y}$, hence $YJ$ has density $e^{-x}$ on $x>0$ by integrating the uniform conditional density $1/y$ from $y=x$ to infinity. The limiting increment is the logarithm of twice a rate-one exponential. Differentiating its cumulant generating function $p\log 2+\log\Gamma(1+p)$ at $p=0$ yields
$$
\mu_\epsilon\longrightarrow\log 2-\gamma_{\rm E},
\qquad
\sigma_\epsilon^2\longrightarrow\pi^2/6 .
$$
Here $\Gamma$ is the gamma function and $\gamma_{\rm E}$ is the Euler constant. The positive limiting variance and bounded third moments verify the Lyapunov condition for the centered triangular array (DS-B97l).

## Passage from the norm to a trace

<!-- CLAIMS: C-006 -->
Write $Q_h=\epsilon_h^{n_h/2}P_h$ and let $a\ge b>0$ be its two singular values. The law under the positive reference is invariant under compact left and right multiplication. To study a conditional law given $a,b$, insert fresh independent compact Haar rotations around the matrix. The trace divided by $a$ then has the law $w+(b/a)\bar w$ with $w$ uniform in the complex unit disk, since a Haar $\mathrm{SU}(2)$ matrix has diagonal entries $w,\bar w$. Its modulus is at most two and at least $|\operatorname{Re}w|$. The normalized length $\|Q_h v\|/a$ lies between the modulus of a uniform spinor's first coordinate and one in the corresponding compact average. The first squared coordinate is uniform on $[0,1]$. These bounds give uniform lower tails for both logarithms, exponentially small when the log bound tends to minus infinity. Thus $\log|\operatorname{tr}Q_h|^2-\log\|Q_h v\|^2$ is bounded in probability uniformly in the damping and loop length. The trace is nonzero with probability one by the same conditional bound (DS-B97l).

<!-- CLAIMS: C-007 -->
Under the positive reference the following centered statistic converges in law to a real normal variable of mean zero and variance $\pi^2/6$:
$$
\frac{\log|\operatorname{tr} P_h|^2-
 n_h[-\log\epsilon_h+\mu_{\epsilon_h}]}{\sqrt{n_h}} .
$$
The $O(h^2 n_h)$ variation bound transfers the convergence of bounded continuous probes to the normalized phase. The finite-damping drift $\mu_{\epsilon_h}$ gives the stated centering for arbitrary joint paths. The limiting drift can replace it when $\sqrt{n_h}(\mu_{\epsilon_h}-\log 2+\gamma_{\rm E})\to0$. At $\epsilon=0.01$ the two numerical implementations give $\mu_\epsilon\approx0.117307388582$ and $\sigma_\epsilon^2\approx1.635203391355$ (DS-B97l).

## Implication for coarse transport

<!-- CLAIMS: C-008 -->
The unscaled trace escapes every bounded set under the reference because the centering per link tends to positive infinity and the fluctuations have order $\sqrt{n_h}$. The same escape holds in absolute variation for the normalized complex marginal, whose variation on any event is bounded by its reference probability divided by $|Z_h|$. Even multiplying the trace by any deterministic scalar cannot yield a tight finite limit with positive mass away from zero. To see this, a positive finite annulus corresponds to an interval of fixed width for the centered logarithm before dividing by $\sqrt{n_h}$. Convergence to a continuous Gaussian forces the maximum probability of an interval of vanishing width to zero, uniformly in its location. Again, domination by the reference passes this conclusion to absolute variation. A tight limit after scalar scaling must therefore be supported at zero. The result applies to distinct-link loops in the stated scaling. It leaves other phase measures and nonlinear renormalizations of Wilson observables open (DS-B97l).
