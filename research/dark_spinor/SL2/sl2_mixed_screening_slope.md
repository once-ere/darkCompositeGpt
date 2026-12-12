# Zero-transfer normalization for the mixed screening correction

## The inverse response and its slope

<!-- CLAIMS: C-001 -->
Use the flat Euclidean reference with real amplitude and transverse vector fields and fermion mass $m>0$. A fluctuation covariance is the leading two-point function. Write the prescribed amplitude and vector covariances as $D_\sigma(s)$ and $D_T(s)$, with $s$ the square of a Euclidean momentum. They are integrals of $(s+\nu)^{-1}$ against positive finite measures in the squared spectral mass $\nu$. The amplitude measure has support starting at $4m^2$. The vector measure also has a massless atom. Let $T_{\mu\nu}(Q,K)$ be the matter triangle, the third derivative per fermion component in two vector directions with momenta $Q,K$ and one amplitude direction with momentum $-Q-K$. As a matrix it satisfies $Q^\mathsf T T=0$ and $TK=0$. Let $\Delta K_T(Q)$ be the mixed two-triangle contribution to the transverse inverse covariance before division by the fermion component count $N$. It is the negative integral of the two covariances times the projected squared triangle divided by three (DS-B99q, DS-B98e, DS-B98f, DS-B98g).

## Derivative of the triangle at zero external momentum

<!-- CLAIMS: C-002 -->
For a fixed internal momentum $K$ with $k=|K|$, write $d_0=m^2+x(1-x)k^2$, where $x$ is one of the triangle's simplex parameters. The other two parameters are $y\in[0,1-x]$ and $z=1-x-y$. To linear order in $Q$, both Ward identities and Euclidean covariance imply the form $C(k)[(Q\cdot K)\delta_{\mu\nu}-K_\mu Q_\nu]$. To see this, the possible parity-even tensors linear in $Q$ are $(Q\cdot K)\delta_{\mu\nu}$, $Q_\mu K_\nu$, $K_\mu Q_\nu$, and $(Q\cdot K)K_\mu K_\nu$. The two Ward identities leave only the stated combination. The smoothness needed to differentiate follows from the positive fermion mass in the simplex denominator (DS-B98e, DS-B98g).

<!-- CLAIMS: C-003 -->
To extract $C(k)$, choose a unit vector perpendicular to $Q$ and $K$ and take its diagonal tensor component. The linear coefficient of $Q\cdot K$ in the simplex integrand is $(4xy-1)/d_0-2xy\,x(1-2x)k^2/d_0^2$. Integrating the second term over $y$ gives a function odd under $x\mapsto1-x$, so its integral is zero. Integrating the first term over $y$ and then averaging its numerator under the same substitution gives the following expression, including the original factor $-m/(2\pi^2)$:
$$
C(k)=\frac{m}{4\pi^2}\int_0^1\frac{1-2x(1-x)}{m^2+x(1-x)k^2}\,dx.
$$

<!-- CLAIMS: C-004 -->
The coefficient is positive. In the Rust replay the parameter integral for $k\ge m$ uses $I_0=4\operatorname{arsinh}(k/(2m))/(k\sqrt{k^2+4m^2})$ and the identity $\int_0^1(1-2x(1-x))/d_0\,dx=(1+2m^2/k^2)I_0-2/k^2$. The Wolfram program integrates the parameter expression itself (DS-B98g).

## Radial integral and prescribed kinetic coefficient

<!-- CLAIMS: C-005 -->
Put $Q=q e_4$ and $K=k(\sin\theta\,e_1+\cos\theta\,e_4)$, where $q=|Q|$. The orthogonal projection on external directions perpendicular to $Q$ retains the first three rows of the triangle. After division by $q^2$, their mean squared norm tends to $C(k)^2 k^2(1+2\cos^2\theta)/3$. The angular measure is $\sin^2\theta\,d\theta/(4\pi^3)$. Its integral against $(1+2\cos^2\theta)/3$ is $1/(16\pi^2)$. The amplitude covariance can be evaluated at $k^2$ in this limit. For bounded $q$, the terms in the subtracted triangle numerator are proportional to $q$ or $q^2$. Using $q^2\le q q_0$ on $[0,q_0]$ gives a common bound proportional to $q$. At large $k$, the bound $|T(Q,K)|/q\le C_0(1+\log k)/k$ for bounded $q$ gives an integrable radial majorant once multiplied by the two covariances. At bounded $k$, smoothness of the triangle and the single $k^{-2}$ vector pole suffice. Dominated convergence then gives the derivative in squared transfer:
$$
\alpha_{\sigma T}=\lim_{q\to0}\frac{\Delta K_T(q e_4)}{q^2}
=-\frac{1}{16\pi^2}\int_0^\infty k^5 D_\sigma(k^2)D_T(k^2)C(k)^2\,dk.
$$

<!-- CLAIMS: C-006 -->
This integral is finite and strictly negative. Rust and Wolfram give $\alpha_{\sigma T}\simeq-0.02483248$ for $m=0.5$ and the positive spectra below. In a convention that fixes the coefficient of $s$ in the transverse inverse covariance per component, this diagram requires a finite local kinetic shift $-\alpha_{\sigma T}/N$. Its contribution after that normalization is $[\Delta K_T(Q)-|Q|^2\alpha_{\sigma T}]/N$. The normalization fixes the contribution of this diagram to the low-transfer slope. Computing the full shift requires the other diagrams and the shift of the gap saddle (DS-B98b, DS-B98f, DS-B98g).

## Numerical reference

<!-- CLAIMS: C-007 -->
For the numerical reference set $m=0.5$, so $4m^2=1$. Write $\ell=\log(\nu/(4m^2))\ge0$, $\beta=(1-e^{-\ell})^{1/2}$, $L=\ell+2\log(1+\beta)$, and $v=\beta-\beta^3/3$. The continuous spectral densities in $d\ell$ are $I_j/[\pi(R_j^2+I_j^2)]$. Take
$$
\begin{aligned}
R_\sigma &=0.02-0.05e^{-\ell}-\beta^2(-2+\beta L)/(8\pi^2),
 & I_\sigma &=\beta^3/(8\pi),\\
R_T &=0.01-(-16/9+2\beta^2/3+vL)/(8\pi^2),
 & I_T &=v/(8\pi).
\end{aligned}
$$

<!-- CLAIMS: C-008 -->
The vector measure additionally has weight $100$ at $\nu=0$. Rust checks the analytic triangle derivative using a centered difference of the original matrix integral and performs four radial refinements. Wolfram independently integrates the Feynman parameter with endpoint resolution and uses adaptive radial quadrature. The matched digits quoted above cover both runs (DS-B99q, DS-B98g).
