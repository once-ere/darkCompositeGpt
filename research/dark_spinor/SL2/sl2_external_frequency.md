# External-frequency test of the SL2.2 scalar gap

## The projected gap equation with an outgoing frequency

<!-- CLAIMS: C-001 -->
Take a flat, zero-temperature model of two equal-mass fermions with opposite charges of magnitude $g=0.4$, mass $m=3$, and Fermi momentum $k_F=2$. The Fermi velocity is $v=k_F/m$. Use a pairing shell $|\xi|<\Omega=0.1$ with common constant density of states $D=mk_F/(2\pi^2)$ per component, and momentum $p=\sqrt{k_F^2+2m\xi}$. The trial scalar gap is $\Delta=\Omega e^{-28.638}$. Evaluate its right-hand side at outgoing Euclidean frequency $\omega$ and outgoing momentum magnitude $k_F$. An internal fermion with Euclidean frequency $\nu$ transfers frequency $\eta=\nu-\omega$ and squared momentum $s$ from $(k_F-p)^2$ to $(k_F+p)^2$ (DS-B95, DS-B96).

<!-- CLAIMS: C-002 -->
Define $w=v\sqrt{s}/(2\Delta)$, $\alpha=\eta/(2\Delta)$, and $H(z)=\int_0^1(1-y^2)/(1+z(1-y^2))\,dy$. Define the density susceptibility $\chi$ and transverse current response $K$ by
$$
 \chi=2g^2D\int_0^1 w^2x^2H(\alpha^2+w^2x^2)\,dx,\qquad K=g^2Dv^2\int_0^1(1-x^2)\alpha^2H(\alpha^2+w^2x^2)\,dx.
$$
Here $x$ is the polar cosine on half of the Fermi surface. Define the auxiliary Gaussian covariance $f=0.7/[1+(\eta/0.15)^2]$ and the combined bare transverse covariance $W_0=1/(s+\eta^2)+f$. The screened density and transverse covariances are $D_{00}=1/(s+\chi)$ and $W_T=W_0/(1+W_0K)$. The total covariance $W_T$ already includes the conditional transverse vertex multiplier $(1+fK)^{-1}$ and the residual auxiliary covariance. The right-hand side divided by the constant gap is
$$
 R_\Delta(\omega)=\int_{-\Omega}^{\Omega}\!\frac{g^2D\,d\xi}{4k_Fp}\int_{-\infty}^\infty\frac{d\nu}{2\pi(\nu^2+\xi^2+\Delta^2)}\int_{(k_F-p)^2}^{(k_F+p)^2}\!\left(D_{00}+\frac{v^2}{2}W_T\right)ds .
$$
A constant solution to this outgoing-frequency extension would require $R_\Delta(\omega)=1$ at every $\omega$. The earlier calculation projected at $\omega=0$ (DS-B95, DS-B96).

## Large outgoing frequency with the full internal frequency integral

<!-- CLAIMS: C-003 -->
For fixed internal frequency $\nu$ and $s>0$, $|\omega|\to\infty$ implies $|\eta|\to\infty$. The inequality $H(z)\le1/z$ for $z>0$ gives $\chi\to0$. Also $0\le W_T\le W_0\to0$. For all $\omega$, use $D_{00}\le1/s$ and $W_T\le1/s+0.7$. The integral over $s$ of this bound grows at most logarithmically at $\xi=0$, and the internal frequency integral of $1/(\nu^2+\xi^2+\Delta^2)$ equals $\pi/\sqrt{\xi^2+\Delta^2}$. For fixed $\Delta>0$, their product is integrable in $\xi$. Dominated convergence therefore applies while $\nu$ still ranges over the real line. Using $|k_F-p|=2m|\xi|/(k_F+p)$, the limiting ratio is
$$
 R_\Delta(\infty)=\frac{g^2D}{8 k_F}\int_{-\Omega}^{\Omega}\frac{4\log(k_F+p)-2\log(2m|\xi|)}{p\sqrt{\xi^2+\Delta^2}}\,d\xi .
$$
The logarithms are in the model's fixed momentum units and their combination is dimensionless (DS-B96).

<!-- CLAIMS: C-004 -->
For a lower bound, put $p_\pm=\sqrt{k_F^2\pm2m\Omega}$ and $L=\operatorname{arsinh}(\Omega/\Delta)$. On either half-shell use $|\xi|=\Delta\sinh u$ with $0<u<L$. Replace $p$ by $p_+$ in the positive weight and $k_F+p$ by $k_F+p_-$ in the logarithm. Then $\sinh u\le e^u/2$ gives
$$
 R_\Delta(\infty)\ \ge\ \frac{g^2D}{4k_Fp_+}\,L\big[4\log(k_F+p_-)-2\log(m\Delta)-L\big].
$$
At the archived trial gap the lower bound exceeds $2.97$. Rust and Wolfram evaluate the limiting integral as approximately $3.20558740$. Thus the trial gap cannot satisfy the outgoing-frequency extension at all frequencies (DS-B96).

<!-- CLAIMS: C-005 -->
The letter $\nu$ in the fermion denominator always denotes internal frequency. The finite-frequency checks integrate both its signs against the screened propagators at $\eta=\nu-\omega$. Wolfram gives approximately $1.000014$ at $\omega=0$, $1.85665$ at $\omega=0.1$, and $3.20812$ at $\omega=10$. The Rust quadrature gives approximately $0.99691$, $1.85484$, and $3.20852$ on its chosen grid. These are values of the right-hand-side ratio, with the analytic lower bound providing the conclusion independently of these finite-frequency errors (DS-B96).

<!-- CLAIMS: C-006 -->
![Outgoing-frequency ratio with density and transverse contributions.](sl2_external_frequency_figure.pdf)

<!-- CLAIMS: C-007 -->
The calculation uses the prescribed scalar-gap polarization and prescribed auxiliary covariance. A momentum- and frequency-dependent solution with a microscopic polarization and fully dressed vertex remains NOT COMPUTED.
