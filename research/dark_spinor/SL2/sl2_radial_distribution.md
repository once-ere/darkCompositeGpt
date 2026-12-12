# Why the radial cutoff limit is a distribution of positive order

## The local test functional

<!-- CLAIMS: C-001 -->
Consider the pure Einstein–Cartan lattice integral in time gauge. At each site a coframe has a positive lapse $s$, a real three-component shift $\boldsymbol\beta$, and a spatial block $B=r\widehat B$ of positive determinant. Here $r>0$ is the Euclidean matrix norm and $\widehat B$ is its unit-norm shape. Write $u=r\boldsymbol\beta$, $v=rs$ and $w=r^2$. The radial density after factoring out the local boost orbit is $v^3\,d^3u\,dv\,dw/2$, with $u$ unrestricted and $v,w$ positive. A regular patch is an open set in the remaining shape and link variables where the derivative with respect to the links of the five curvature coefficients per site is onto. In such a patch use the coefficients as local coordinates $(g,Y,Z)$ after absorbing the gravitational prefactor. The three-vector $g$ pairs with $u$, $Y$ with $v$, and $Z$ with $w$. The cosmological term at one site has phase $-c v w$, where $c$ is a constant multiple of the cosmological constant times the positive shape determinant (DS-G98h, DS-G98j).

<!-- CLAIMS: C-002 -->
Fix a compact regular chart around a zero of the curvature-coordinate map. The shift integration yields a Dirac delta in $g$. A Dirac delta is the distribution that evaluates a test at zero. The other remaining coordinates at a site have a distribution with kernel specified by the pairing

<!-- CLAIMS: C-003 -->
$$
 F_c[\varphi,\psi]=\int_0^\infty v^3\,\Phi(v)
       \left[\int_0^\infty \Psi(w)e^{-ic v w}\,dw\right]dv,
 \quad
 \Phi(v)=\int_{\mathbb R} e^{ivY}\varphi(Y)dY,\quad
 \Psi(w)=\int_{\mathbb R}e^{iwZ}\psi(Z)dZ .
$$

<!-- CLAIMS: C-004 -->
Here $\varphi$ and $\psi$ are smooth compactly supported real tests and constant volume factors are suppressed. Their Fourier transforms $\Phi,\Psi$ decay faster than every inverse power. Thus the indicated curvature-first pairing is absolutely convergent. A distribution is a linear functional on smooth compactly supported tests, continuous with respect to their derivatives as well as values. A locally finite complex measure would satisfy an absolute bound by the test's supremum norm on each compact support, with the bound given by the total variation on that support (DS-G98h, DS-G98j).

## Bounded tests with unbounded pairings

<!-- CLAIMS: C-005 -->
Choose $\varphi$ nonnegative, smooth, nonzero, and supported in $1<Y<2$. Choose $\psi$ smooth, compactly supported and even, with $\psi(0)>0$ and positive integral. For positive integers $n$ use $\varphi_n(Y)=\varphi(nY)$. The functions have a fixed supremum norm, and their supports approach zero within the chart. Their Fourier transforms are $n^{-1}\Phi(v/n)$ (DS-G98j).

<!-- CLAIMS: C-006 -->
For $c=0$, integrate $\Psi$ on the positive half-line to obtain $\pi\psi(0)$ by evenness and Fourier inversion. On the support of $\varphi_n$, the lapse distribution is the ordinary function $6/Y^4$, as follows from the damped transform $6/(Y+i\delta)^4$ as $\delta\downarrow0$. Consequently

<!-- CLAIMS: C-007 -->
$$
 F_0[\varphi_n,\psi]=6\pi\psi(0)\,n^3
                  \int_1^2 \frac{\varphi(Y)}{Y^4}\,dY .
$$

<!-- CLAIMS: C-008 -->
The coefficient is strictly positive (DS-G98g, DS-G98j).

<!-- CLAIMS: C-009 -->
For $c\ne0$ let $J_c(v)=\int_0^\infty\Psi(w)e^{-ic v w}\,dw$. Integration by parts gives $J_c(v)=\Psi(0)/(icv)+O(v^{-2})$ as $v\to\infty$. These estimates and the bound $|J_c(v)|\le C/(1+v)$ are uniform when $c$ stays in a compact interval separated from zero. Substitute $v=nz$ in the full pairing. Dividing it by $n^2$ gives an integral of $z^3\Phi(z)nJ_c(nz)$. For $z>0$, the last factor tends to $\Psi(0)/(icz)$ and is bounded in magnitude by $C/z$. Domination by the rapidly decaying $z^2|\Phi(z)|$ gives

<!-- CLAIMS: C-010 -->
$$
 \lim_{n\to\infty}n^{-2} F_c[\varphi_n,\psi]
 =\frac{\Psi(0)}{ic}\int_0^\infty z^2\Phi(z)\,dz
 =-\frac{2\Psi(0)}{c}\int_1^2\frac{\varphi(Y)}{Y^3}\,dY .
$$

<!-- CLAIMS: C-011 -->
The last equality follows from the half-line transform of $z^2$: for $Y>0$ its damped value tends to $-2i/Y^3$. The displayed coefficient is nonzero, and the convergence is uniform on the specified intervals of $c$ (DS-G98j).

## Consequence for the local coframe and link law

<!-- CLAIMS: C-012 -->
On a compact chart the smooth positive density in curvature and spectator coordinates has a bounded reciprocal on any smaller compact patch. Include this reciprocal in the test to obtain the product form above and use a fixed test in $g$ with nonzero value at zero. At sites other than a chosen site, use fixed compact tests with nonzero radial pairings. Such tests exist by fixing one sufficiently large scaling parameter at each site in the preceding construction. Their pairings are continuous in the spectator coordinates because of rapid Fourier decay. A sufficiently small spectator patch then keeps the integrated leading coefficient nonzero. For a nonzero cosmological constant, the shape determinant is bounded away from zero on that patch, so the bounds uniform in $c$ apply. Hence the full local functional produces unbounded pairings on tests uniformly bounded in supremum norm with supports in one compact set. No locally finite complex measure on that chart represents it. Multiplying by a finite nonzero normalization leaves this conclusion in force (DS-G98j).

<!-- CLAIMS: C-013 -->
As a check on the scaling, the replay uses Gaussian tests and normalizes by $(2\pi)^{3/2}$. Scaling the lapse test by $n$ changes the coupled Gaussian integral to $n^3$ times the same integral at cosmological coefficient $cn$. At $c=0$ the normalized pairing grows as $n^3$. For $c\ne0$ its imaginary part divided by $n^2$ tends to $-1/(2c)$. The proof with compact tests above is the local finite-measure result. The Gaussian replay independently checks the change of power when the cosmological phase couples the positive radial variables (DS-G98h, DS-G98j).

<!-- CLAIMS: C-014 -->
![Rescaled Gaussian pairings for zero and nonzero cosmological coefficient (DS-G98j).](sl2_radial_distribution_figure.pdf)

<!-- CLAIMS: C-015 -->
A continuum construction that extends this local prescription would have to work with oscillatory distributions and specify how their normalized correlation functions are defined. This result leaves changes of contour, additions to the cutoff action, and restrictions to a different class of observables open (DS-G98j).
