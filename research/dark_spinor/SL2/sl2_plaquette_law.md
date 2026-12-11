# Normalized rapidity in the one-plaquette SL2 measure

## Conditional integral

<!-- CLAIMS: C-001 -->
The SL2 revision uses $\mathrm{SL}(2,\mathbb C)$, the group of complex two-by-two matrices with determinant one. A plaquette is the ordered product of the transporters on the boundary of one lattice face. Fix the Lorentz coframe, a basis of one-forms, to the orthonormal coordinate coframe. Fix three transporters on one timelike plaquette to the identity. Integrate the fourth transporter using the group-invariant Haar measure. Let $r\geq0$ denote its Lorentz boost rapidity. Let $a>0$ be the lattice spacing, $\kappa>0$ the gravitational coupling, $\gamma=a^2/(2\kappa)$ the weight of the plaquette action, and $\epsilon>0$ the damping parameter. The earlier angular integration with damping $e^{-\epsilon\cosh r}$ gives the nonnegative radial weight $w_\epsilon(r)=e^{-\epsilon\cosh r}\sin^2(\gamma\sinh r)$ up to a constant in $r$. Define $N_\epsilon=\int_0^\infty w_\epsilon(r)\,dr$. If $K_0$ is the modified Bessel function of the second kind of order zero, then $N_\epsilon=[K_0(\epsilon)-K_0(\sqrt{\epsilon^2+4\gamma^2})]/2$. The normalized radial probability is $w_\epsilon(r)\,dr/N_\epsilon$ (DS-G97h, DS-G97j).

## Fixed lattice spacing

<!-- CLAIMS: C-002 -->
With $\gamma>0$ fixed, take $0<\epsilon<1$ and set $L_\epsilon=\log(1/\epsilon)$. The small-argument expansion of $K_0$ gives $N_\epsilon=L_\epsilon/2+O_\gamma(1)$, where $O_\gamma(1)$ is bounded as $\epsilon\to0^+$ at fixed $\gamma$. On each finite interval $[0,R]$ the weight integrates to at most $R$. The probability of that interval tends to zero. A family of probabilities is tight if for any prescribed positive error it puts all but that error in a common compact set. This family lacks tightness as damping is removed. In particular, it has no weak probability limit on $[0,\infty)$, where weak convergence means convergence of integrals of all bounded continuous functions. Any such limit would give zero integral to every continuous function supported on a finite interval and hence would have zero total probability (DS-G97h, DS-G97j).

<!-- CLAIMS: C-003 -->
For $0<u<1$, the damping factor differs from one by at most $\epsilon\cosh(uL_\epsilon)$ on $[0,uL_\epsilon]$. The integrated error is bounded by $u L_\epsilon\epsilon\cosh(uL_\epsilon)$, which tends to zero at fixed $u<1$. Write the undamped weight as $[1-\cos(2\gamma\sinh r)]/2$ and put $t=\sinh r$. The cosine term is integrated against the positive decreasing function $(1+t^2)^{-1/2}$. Integration by parts against the primitive $\sin(2\gamma t)/(2\gamma)$ bounds that integral uniformly in its upper endpoint by $1/(2\gamma)$. The numerator for $\mathbb P(r/L_\epsilon\leq u)$ is therefore $uL_\epsilon/2+O_\gamma(1)$. The ratio tends to $u$. Monotonicity gives the endpoint limits at zero and one. Thus $r/L_\epsilon$ converges in distribution to the uniform probability on $[0,1]$. The fixed-$\gamma$ samples are plotted in the left panel of the accompanying figure (DS-G97j).

## Joint spacing and damping limit

<!-- CLAIMS: C-004 -->
Keep $b=\gamma/\epsilon>0$ fixed and use $y=\epsilon\sinh r$. Equivalently, take $a^2=2\kappa b\epsilon$ at fixed $\kappa$. The unnormalized density in $y$ becomes
$$
g_\epsilon(y)=\frac{e^{-\sqrt{\epsilon^2+y^2}}\sin^2(by)}{\sqrt{\epsilon^2+y^2}},\qquad y>0.
$$
It is bounded by $e^{-y}\min(1,b^2y^2)/y$, an integrable function, and converges pointwise to $g_0(y)$. Its integral tends to $\log(1+4b^2)/4$. This follows by differentiating $\int_0^\infty g_0(y)\,dy$ in $b$, integrating $e^{-y}\sin(2by)$ over $y$, and using the zero integral at $b=0$. By dominated convergence the normalized densities converge in the norm given by the integral of their absolute difference. The limiting density is
$$
p_b(y)=\frac{4e^{-y}\sin^2(by)}{y\log(1+4b^2)},\qquad y>0.
$$
It depends on $b$. For example, the probabilities of $y\leq1$ at $b=1/2,1,2$ are about $0.367804$, $0.569827$, and $0.868949$. The samples and their limits appear in the right panel of the accompanying figure (DS-G97j).

<!-- CLAIMS: C-005 -->
At fixed $b>0$ the interval $r\leq R$ becomes $y\leq\epsilon\sinh R$. Its probability tends to zero by the convergence of the densities and the absence of an atom at zero in the limiting density. Also $r/L_\epsilon$ converges in probability to one. For any fixed $0<\eta<M<\infty$, the identity $r=\operatorname{arsinh}(y/\epsilon)$ gives uniform convergence of that ratio to one on $[\eta,M]$. The limiting probability outside that interval can be made arbitrarily small. These conclusions concern two paths for this normalized single-plaquette radial probability (DS-G97j).

## Remaining continuum problem

<!-- CLAIMS: C-006 -->
The oscillatory joint measure with shared links, fluctuating coframes and dynamical matter, and the cutoff-independent interacting theory derived from it, are NOT COMPUTED here.
