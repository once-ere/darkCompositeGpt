# Coupled Cartan Abel limit and the many-cell spacing obstruction

<!-- CLAIMS: C-001 -->
Work on an isotropic-curvature family of the dressed Cartan lattice with positive coframe volume $v=\det e$ and lattice spacing $a$. Write the extra Lorentz-vector form as a dimensionless matrix $F=f e^{-1}$ in the coframe. Keep its diagonal restriction $F=\operatorname{diag}(x,x,y,y)$ with real amplitudes $x,y$. The two retained amplitudes are integrated with the prescribed measure $dx,dy$. For the coefficient $A=\beta+2\kappa\chi>0$, $\beta$ is the mixed coframe coupling, $\kappa$ is the Cartan bracket sign, and $\chi$ is the imposed isotropic curvature offset. At fixed $A$ the restricted interaction is
$$
U_A(x,y)=2A[(\operatorname{tr}F)^2-\operatorname{tr}(F^2)]+24\det F
        =4A(x^2+y^2)+16Axy+24x^2y^2 .
$$
Choose the continuum normalization and the grading coupling equal to one so the cell coefficient is $\alpha=a^4v$. Allow $v$ to range over a compact positive interval when comparing conditional weights. The calculation treats the other coframe and Lorentz-connection coordinates as external data (DS-G99t).

<!-- CLAIMS: C-002 -->
For the pair amplitudes use the same real damping $\epsilon>0$ on $x^2+y^2$ in $e^{i\alpha U_A}$. With $c(x)=4A+24x^2$, the $y$ Gaussian gives
$$
I_\epsilon(\alpha,A)=\sqrt\pi\int_{\mathbb R}\!
\frac{\exp[(-\epsilon+4iA\alpha)x^2
            -64A^2\alpha^2 x^2/(\epsilon-i\alpha c(x))]}
     {\sqrt{\epsilon-i\alpha c(x)}}\,dx .
$$
At fixed $\alpha>0$, the limit can be taken after the $y$ Gaussian. For large $|x|$, the remaining undamped amplitude is $O(|x|^{-1})$ and its derivative is $O(|x|^{-2})$ after factoring out $e^{4iA\alpha x^2}$. Integration by parts against that quadratic phase bounds the tails uniformly for $\epsilon$ in a bounded interval down to zero. The derivative of the additional factor $e^{-\epsilon x^2}$ contributes a bound proportional to $\int_R^\infty \epsilon e^{-\epsilon x^2}dx/x\le 1/(2R^2)$. The positive-damping limit is therefore defined on this two-amplitude cycle (DS-G99t).

<!-- CLAIMS: C-003 -->
Put $x=\sqrt{A/6}\sinh t$ and $z=2\alpha A^2/3$. The limit is
$$
\begin{aligned}
I(\alpha,A)&=e^{i\pi/4}\sqrt{\frac{\pi}{24\alpha}}J(z),\\
J(z)&=e^{-9iz/2}K_0(-iz/2)+2\int_0^\infty\!dt,
 e^{iz\sinh^2t}\left[e^{-4iz\tanh^2t}-e^{-4iz}\right].
\end{aligned}
$$
Here $K_0$ is the modified Bessel function continued from its right half-plane. The subtracted integrand is absolutely integrable. Truncating the remainder at $t=L_t$ costs at most $8z(1-\tanh L_t)$. For $A=v=1$ and $a=1/8$, independent evaluations with remainder truncated at $L_t=6$ give $J_{L_t}\simeq9.533457545473+1.565116148757i$. Direct quadrature of the damped formula approaches the same Abel prescription as damping decreases in the tested sequence (DS-G99t). [NIST DLMF, Eqs. 10.31.2 and 10.32.9](https://dlmf.nist.gov/10.32.E9).

<!-- CLAIMS: C-004 -->
The small-$z$ expansion is $J(z)=-\log(z/4)-\gamma_E+i\pi/2+O(z|\log z|)$, with Euler's constant $\gamma_E$. The four-component grading integral at positive coefficient $\alpha$ contributes $-i v\pi^2/\alpha^2$. Hence, after dividing the product of grading and two-amplitude factors by the same product at $v=1$, the complex cell ratio is
$$
r_a(v)=v^{-3/2}\frac{J(2a^4v A^2/3)}{J(2a^4 A^2/3)}
       \longrightarrow v^{-3/2}.
$$
The convergence is uniform for $v$ in compact subsets of the positive axis at fixed $A>0$ (DS-G99s, DS-G99u).

<!-- CLAIMS: C-005 -->
Consider a unit coordinate four-volume made of $a^{-4}$ independent identical cells with fixed $v$, and put $L_a=-\log a^4$. The box weight normalized at $v=1$ is $r_a(v)^{a^{-4}}$. Even after removing $v^{-3/2}$ at every site,
$$
\log \left|[v^{3/2}r_a(v)]^{a^{-4}}\right|
  =-\frac{a^{-4}}{L_a}\log v+O(a^{-4}L_a^{-2}).
$$
The residual modulus diverges for $0<v<1$ and tends to zero for $v>1$. Its logarithm tends to positive and negative infinity, respectively. The cutoff study verifies the coefficient $-\log v$ in the scaled logarithm of the residual. A field-independent normalization and the leading coframe power are insufficient for this product continuum prescription. A renormalized interacting continuum with all auxiliary directions, Lorentz links, and fluctuating coframe is **NOT COMPUTED** (DS-G99u).
