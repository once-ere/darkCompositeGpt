# Normalization required for bounded Wilson traces with independent Haar damping

## Finite-lattice setting

<!-- CLAIMS: C-001 -->
Let $G=\mathrm{SL}(2,\mathbb C)$ be the complex determinant-one matrix group. At mesh spacing $h$ take the fine-link reference to be the product of independently damped Haar measures on $G$, each at positive damping $\epsilon$. In a Cartan decomposition $U=k_1\operatorname{diag}(e^{r/2},e^{-r/2})k_2$, the two compact factors $k_1,k_2$ are independent Haar $\mathrm{SU}(2)$ matrices, and $r\ge0$ has density proportional to $e^{-\epsilon\cosh r}\sinh^2 r$. The other variables can include site coframes with any conditional law given the links. Write $\mathbb P_0$ and $\mathbb E_0$ for the positive joint reference and its expectation. For a measurable real phase $S$ of all variables let $Z=\mathbb E_0e^{iS}$ and let $\mu=e^{iS}\mathbb P_0/Z$ when $Z\ne0$. In particular $S$ can couple the links, coframes, and matter. This construction has total variation norm $\|\mu\|_{\rm TV}=1/|Z|$, because the modulus of the density is constant (DS-B97n).

<!-- CLAIMS: C-002 -->
Let $P=U_n\cdots U_1$ be the oriented product around a closed loop traversing each of $n$ distinct underlying links exactly once. Reverse traversal of a stored link uses its inverse, with the same reference law. The Wilson trace is $\operatorname{tr}P$. A frame change conjugates $P$ at the starting site and gives the same trace. Denote the distribution of the trace under $\mu$, which is a complex measure on $\mathbb C$, by $\nu$ (DS-B97n).

## A reference bound uniform in the phase

<!-- CLAIMS: C-003 -->
For a fixed unit spinor $v\in\mathbb C^2$, the squared length $\|Uv\|^2$ conditional on $r$ is uniform on $[e^{-r},e^r]$, since the first squared coordinate after compact rotation is uniform on $[0,1]$. Hence its inverse has conditional mean $r/\sinh r$, with the value one at $r=0$. Define $\eta_\epsilon=\mathbb E_0\|Uv\|^{-2}$. Multiplying the independent matrices into a unit spinor, renormalizing after each step, and using compact invariance makes the conditional negative moment at every step equal to $\eta_\epsilon$. Iterated expectation gives $\mathbb E_0\|Pv\|^{-2}=\eta_\epsilon^n$ (DS-B97n).

<!-- CLAIMS: C-004 -->
Let $A\ge1$ be the larger singular value of $P$ and use $\det P=1$ to write the smaller singular value as $A^{-1}$. Compact bi-invariance allows the distribution of the trace at given singular values to be computed by inserting independent Haar rotations on the left and right. It is the law of $A w+A^{-1}\bar w$ for $w$ uniform in the complex unit disk. If $A\ge\sqrt 2$, its modulus is at least $A|w|/2$, so the probability of $|\operatorname{tr}P|\le M$ conditional on $A$ is at most $4M^2/A^2$ for $M>0$. For $A<\sqrt 2$ the probability is at most $1\le2/A^2$. Since $\|Pv\|\le A$, the result after averaging is
$$
\mathbb P_0(|\operatorname{tr}P|\le M)\le c_M\,\eta_\epsilon^n,\qquad c_M=\max(2,4M^2).
$$
This estimate uses the positive reference only. The reference link damping enters entirely through the one-link negative moment (DS-B97n).

## The rate as link damping is removed

<!-- CLAIMS: C-005 -->
For $j=0,1$ define $K_j(\epsilon)=\int_0^\infty e^{-\epsilon\cosh r}\cosh(jr)\,dr$, the corresponding modified Bessel functions of the second kind. Integration by parts in the radial numerator $\int_0^\infty r\sinh r\,e^{-\epsilon\cosh r}\,dr$ and denominator $\int_0^\infty \sinh^2r\,e^{-\epsilon\cosh r}\,dr$ gives
$$
\eta_\epsilon=\frac{K_0(\epsilon)}{K_1(\epsilon)}
       \sim \epsilon\log(1/\epsilon)\quad(\epsilon\downarrow0).
$$
For the asymptotic, set $y=\epsilon\cosh r$. In $K_0$, replacing $e^{-y}$ by one on $[\epsilon,1]$ incurs a bounded error and the integral there becomes $\operatorname{arcosh}(1/\epsilon)$. The tail above one is bounded. Also $\epsilon K_1=\int_\epsilon^\infty e^{-y}\sqrt{y^2-\epsilon^2}\,dy\to1$. At $\epsilon=0.01$ the inverse moment is approximately $0.047224775746$, and the resulting reference bound for $n=4$, $M=3$ is $1.790532127\times10^{-4}$ (DS-B97n).

## Consequence for interacting prescriptions

<!-- CLAIMS: C-006 -->
The total variation of the complex trace marginal on the disk of radius $M$ is at most $\|\mu\|_{\rm TV} c_M\eta_\epsilon^n$. If the variations of the trace marginals are tight along a joint refinement and damping-removal sequence, some fixed disk eventually carries variation at least one half. This follows because every trace marginal has complex mass one. Therefore a necessary condition is
$$
\|\mu\|_{\rm TV}\ge \frac{1}{2c_M}\eta_\epsilon^{-n}.
$$
In particular, for fixed-size loops with distinct links of length $n$ of order $h^{-1}$, the logarithm of the required variation grows at least as $n[\log(1/\epsilon)-\log\log(1/\epsilon)+o(1)]-\log(2c_M)$. The bound holds regardless of the coupling constants and cancellation patterns in the real phase. A gauge choice applied as a change of variables in this same ensemble preserves the Wilson trace distribution, so it preserves the obstruction. This result identifies the normalization cost within the independent damped Haar reference and unit-modulus phase family. It leaves measures with a changed modulus, a changed link reference or a weaker distributional limit open (DS-B97n).
