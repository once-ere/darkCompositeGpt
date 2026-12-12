# A spatially filtered composite in the interacting pair law

## A product that preserves temporal support and the linear term

<!-- CLAIMS: C-001 -->
Use the four-dimensional flat periodic box and the pair law with spatially constant fluctuations excluded. Fix the mean field $(m,0)$, $m>0$, and write $\sigma=m+a$, $\pi=b$. Let $H_{\tau,\mathrm{sp}}$ act at each time with spatial Fourier multiplier $e^{-\tau|\mathbf p|^2}$ for fixed $\tau>0$. With $H=H_{\tau,\mathrm{sp}}$, define
$$
B_\tau(u,v)=(Hu)v+u(Hv)-(Hu)(Hv),\qquad
\chi_\tau=B_\tau(\sigma,\sigma)+B_\tau(\pi,\pi)-m^2 .
$$

<!-- CLAIMS: C-002 -->
The two-input multiplier $w_\tau(\mathbf p,\mathbf r)=e^{-\tau|\mathbf p|^2}+e^{-\tau|\mathbf r|^2}-e^{-\tau(|\mathbf p|^2+|\mathbf r|^2)}$ is one when either input is constant. Hence $\chi_\tau=2ma+B_\tau(a,a)+B_\tau(b,b)$. The constant-input identity preserves the original linearization at every retained transfer. Temporal locality here means that the smoothing operator uses only spatial neighbors in the same time slice. The composite is invariant under simultaneous constant orthogonal rotation of both real pair components (DS-B98n, DS-B98t, DS-B98y).

## Gaussian control across all refinements

<!-- CLAIMS: C-003 -->
Use orthonormal Fourier modes on volume $\mathcal V=(2\pi)^4$. The amplitude and phase covariances are $D_j(|p|^2)/N$, where $N$ is fixed and $D_j(s)=\int d\mu_j(\nu)/(s+\nu)$ with finite positive mass $S_j=\int d\mu_j$. Both input spatial momenta of each term are nonzero. At each mesh form the pointwise product after trigonometric extension of the two lattice fields, independently of the cell interpolation used for the energy. In these Fourier extensions replace $|p|^2$ by its nearest-neighbor symbol and $|\mathbf p|^2$ by the corresponding spatial symbol. These symbols are bounded below by a common positive multiple of the momentum squares on the lattice Fourier domain (DS-B98t, DS-B98y).

<!-- CLAIMS: C-004 -->
At either a finite cutoff or mesh, the mean of each filtered square is a single mode sum with opposite inputs, bounded in absolute value by a constant times
$$
\sum_{\mathbf p\ne0,\;p_4\in\mathbb Z}
 \frac{e^{-c\tau|\mathbf p|^2}}{p_4^2+|\mathbf p|^2}
$$
for some cutoff-independent $c>0$. The sum is finite. For a smeared test $f$, the variance of the centered square is the sum of the two positive cross-pairings. Its kernel uses $|\widehat f(p+r)|^2$ and the square of the two-input multiplier. The bound $w_\tau^2\le2(e^{-2\tau|\mathbf p|^2}+e^{-2\tau|\mathbf r|^2})$ separates the two cases. In the case with the first input smoothed, the sum over the other input is bounded uniformly by a constant times $\sum_r|\widehat f(p+r)|^2$ because $\mathbf r\ne0$ implies $D_j(|r|^2)\le S_j$. The latter sum is bounded by the squared $L^2$ norm of the test, up to its fixed Fourier normalization. The remaining sum over the smoothed input is the finite sum displayed above. Interchanging the inputs gives the other bound. The same argument holds for the uniform lattice symbol bounds (DS-B98y).

<!-- CLAIMS: C-005 -->
Couple the real Gaussian Fourier modes across cutoffs and meshes. For the smeared composite, the noncentered term is the mean plus a quadratic Gaussian sum plus the linear term. The mean converges by dominated convergence. The squared-kernel estimate gives mean-square convergence of the centered part of the composite by dominated convergence of the Gaussian contractions. The linear term converges in mean square on each test by the usual covariance bound. These estimates define $\chi_\tau(f)$ without a logarithmic normalization and do not change the linear term $2ma$ (DS-B98y).

## Passing to the interacting law

<!-- CLAIMS: C-006 -->
Use the spatially smoothed quartic energy $A_h=\int |H_{\tau,\mathrm{sp}}u_h|^4$ with the mesh's piecewise-constant interpolation for the energy. The mesh construction already gives first-mean convergence of the nonnegative Boltzmann weights $e^{-\gamma A_h}$ and a uniform positive lower bound for their normalizers. The normalized weights are therefore uniformly bounded on the common Gaussian coupling. The mean-square estimates for the Fourier-extended composite tests pass to expectations weighted by these densities. More explicitly, joint bounded continuous functions of the fields and a finite list of composite tests converge in first mean on the Gaussian coupling. Multiplying by the convergent weights and dividing by their normalizers gives convergence of the same joint observables under the interacting law (DS-B98t, DS-B98y).

<!-- CLAIMS: C-007 -->
For a smooth test supported strictly in the positive half of the time circle, one can approximate the composite by smoothing both input fields in time with nonnegative even mollifiers of integral one whose time support shrinks to zero. For sufficiently small supports all these approximants use only the positive-time algebra. Their multipliers are at most one in modulus and converge mode by mode to one, so the same squared-kernel bound gives convergence on the test. Thus the limit is measurable in that algebra and inherits temporal reflection positivity for bounded functions of its positive-time tests from the interacting pair measure. This argument uses the scalar pullback reflection convention and fixed positive spatial heat time (DS-B98t, DS-B98y).

## Independent finite-mode check

<!-- CLAIMS: C-008 -->
At $\tau=0.25$, $m=0.5$, $N=3$, choose the outgoing spatial momentum $\mathbf Q=(1,0,0)$ and use the modulus variance of its normalized complex Fourier coefficient. Both input spatial modes are restricted componentwise to absolute value at most $10$, and both temporal inputs to absolute value at most $16$. The Gaussian amplitude-square variances at temporal transfers $0,1,4$ are approximately $0.557569001260$, $0.537044843747$ and $0.358502869331$. The Gaussian phase-square variances are approximately $5.893184373523$, $5.318049745427$ and $2.453269244128$. Both programs sum the two input cutoff domains. Rust also increases the temporal cutoff (DS-B98y).

<!-- CLAIMS: C-009 -->
For replay let $\ell=\log[\nu/(4m^2)]$, $\beta=\sqrt{1-e^{-\ell}}$, $R_0=(-2+\beta[\ell+2\log(1+\beta)])/(8\pi^2)$, $R_\sigma=.02-.05e^{-\ell}-\beta^2R_0$, $R_\pi=.02-R_0$, $I_\sigma=\beta^3/(8\pi)$ and $I_\pi=\beta/(8\pi)$. The continuous measures have densities $I_j/[\pi(R_j^2+I_j^2)]$ in $d\ell$. The phase also has weight $50$ at $\nu=0$. The numerical checks concern the Gaussian inputs, and the interacting convergence uses the bounded-density argument. This constructs a replacement composite of the flat interacting pair fields at a fixed spatial scale. Products of this composite in the full nonlinear SL2 action and the integral over fluctuating coframes and noncompact links require additional control (DS-B99q, DS-B98t, DS-B98y).
