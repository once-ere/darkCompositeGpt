# A regulated SL2 Lorentz lattice measure

## Variables and action

<!-- CLAIMS: C-001 -->
Use a finite oriented hypercubic lattice of spacing $a>0$, a real oriented invertible coframe $e_{x,\mu}^a$ at each vertex $x$, and independent links $V_{xy}\in\mathrm{SL}(2,\mathbb C)$ with $V_{yx}=V_{xy}^{-1}$. Each site has a time orientation with the column $e_{x,0}$ future timelike. Write $\eta=\operatorname{diag}(1,-1,-1,-1)$ and $g_{x,\mu\nu}=e_{x,\mu}^{\mathsf T}\eta e_{x,\nu}$. Denote the Lorentz vector image of $V$ by $L(V)$, obtained by congruence on Hermitian $2\times2$ matrices. An internal frame transformation $s_x$ sends $e_{x,\mu}\mapsto L(s_x)e_{x,\mu}$ and $V_{xy}\mapsto s_x V_{xy}s_y^{-1}$. This calculation keeps the compact matter fields fixed and treats the Lorentz and coframe sector (DS-G97b, DS-G97f).

<!-- CLAIMS: C-002 -->
Let $P_{x,\mu\nu}$ be the oriented plaquette rooted at $x$. Form the lattice curvature
$$
R_{x,\mu\nu}{}^{ab}
=-\frac{[L(P_{x,\mu\nu})-L(P_{x,\mu\nu})^{-1}]^a{}_c\,\eta^{cb}}{2a^2}.
$$
The sign chooses minus the connection-commutator curvature. Use the first-order action
$$
S_a=\sum_x \frac{a^4 v_x}{2\kappa_{\rm grav}}
       \left(e_{x,a}{}^\mu e_{x,b}{}^\nu R_{x,\mu\nu}{}^{ab}
             -2\Lambda_{\rm cos}\right),
$$
with $v_x=\det(e_{x,\mu}^a)>0$, inverse coframe $e_{x,a}{}^\mu$, Newton parameter $\kappa_{\rm grav}=8\pi G_N>0$, and cosmological constant $\Lambda_{\rm cos}$. The plaquette transforms by conjugation at its root, and the inverse coframe contraction gives local Lorentz invariance. The lattice phase is $e^{iS_a}$. The regulator used below keeps the graph finite and the density integrable (DS-G97b, DS-G97f).

## Gauge fixing and damping

<!-- CLAIMS: C-003 -->
Write $e_{x,0}=s_{0,x}n_x$ with $s_{0,x}=\sqrt{g_{x,00}}>0$ and $n_x$ a future unit timelike vector. For a link define $u_{xy}=n_x^{\mathsf T}\eta L(V_{xy})n_y=\cosh r_{xy}\ge1$. Covariance at both endpoints leaves $u_{xy}$ invariant. Prescribe $e^{-\epsilon u_{xy}}$ for $\epsilon>0$, and restrict the invariant coframe metric entries to a compact domain with $g_{00}$ and $v_x$ bounded away from zero. Use real coframe Lebesgue density and the link Haar density before quotienting gauge volume (DS-G97d, DS-G97f).

<!-- CLAIMS: C-004 -->
Gauge-fix each $n_x$ to $(1,0,0,0)$. The starting time column has polar density $d^4e_{x,0}=s_{0,x}^3 ds_{0,x}\,d^3\boldsymbol n_x/n_x^0$. The boost that takes $n_x$ to the time axis has unit determinant on the other coframe columns, and left and right multiplication by the endpoint boosts preserve link Haar densities. Thus omission of the $d^3\boldsymbol n_x/n_x^0$ orbit factor divides out the noncompact local frame volume. The residual rotations have compact normalized Haar measure. In the time gauge each other column has time component $g_{0i}/s_{0,x}$ and bounded spatial norm from the metric restriction. The remaining coframe density on the prescribed domain has finite mass. Each link contributes at most the radial factor $\int_0^\infty \sinh^2r\,e^{-\epsilon\cosh r}dr$, times the finite angular and compact rotation normalization. The oscillatory numerator and denominator for a bounded observable invariant under the residual rotations converge absolutely at fixed cutoffs. Their ratio is defined when the restricted partition function is nonzero (DS-G97b, DS-G97d, DS-G97f).

## Two limits

<!-- CLAIMS: C-005 -->
In the noncommuting boost benchmark, measure the spacing in fixed units and write spin generators $X=\sigma_1/2$ and $Y=\sigma_3/2$ and the dimensionless plaquette as $P(a)=e^{aX}e^{aY}e^{-aX}e^{-aY}$. Its vector projection before the action sign is $[L(P(a))-L(P(a))^{-1}]/(2a^2)$. Rust reduces the maximum error relative to the commutator from $0.1009836731$ at $a=0.2$ to $0.0062502441$ at $a=0.0125$. Wolfram simplifies the term of order $a^2$ in the numerator divided by two to the corresponding vector Lie-algebra commutator exactly (DS-G97f).

<!-- CLAIMS: C-006 -->
An undriven link has radial normalization $K_1(\epsilon)/\epsilon$ and that factor grows as $\epsilon^{-2}$. Here $K_1$ is the modified Bessel function of the second kind. Normalizing this isolated positive density sends its probability outside every finite rapidity ball as $\epsilon\to0^+$. A local frame quotient therefore does not by itself remove the dynamical link regulator. Oscillatory cutoff removal for the interacting link and coframe integral, infinite volume, and the physical quantum continuum limit are NOT COMPUTED (DS-G97d).
