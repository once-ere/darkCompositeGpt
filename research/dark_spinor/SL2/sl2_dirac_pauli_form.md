# The transverse Pauli vertex at all spacelike transfers in a flat Dirac reference

## Observable and kinematics

<!-- CLAIMS: C-001 -->
Use one charged Dirac fermion of physical mass $m>0$ coupled minimally to an Abelian vector field with charge coupling $g$. The metric in this section is Minkowski, $\eta=\operatorname{diag}(1,-1,-1,-1)$. The matrices $\gamma^\mu$ satisfy $\{\gamma^\mu,\gamma^\nu\}=2\eta^{\mu\nu}I_4$, and $\sigma^{\mu\nu}=i[\gamma^\mu,\gamma^\nu]/2$. Let $p^2={p'}^2=m^2$ for the incoming and outgoing external fermions, with momentum transfer $q=p'-p$ and $s=-q^2\ge0$. These are on-shell fermions and spacelike transfers. The charge-stripped on-shell vector vertex between Dirac spinors is parametrized by $\gamma^\mu F_1(-s)+i\sigma^{\mu\nu}q_\nu F_2(-s)/(2m)$. The Pauli form factor $F_2$ multiplies a transverse term by antisymmetry of $\sigma^{\mu\nu}$. This term can affect the response to a transverse probe without changing the contraction of the vertex with $q_\mu$ (DS-B99k, DS-B99l).

<!-- CLAIMS: C-002 -->
Use the one-loop vertex with a free photon in Feynman gauge, with a small photon mass $\lambda$ as the infrared regulator. The tree value of $F_2$ is zero because the minimal vertex is $\gamma^\mu$. The calculation isolates the one-loop Pauli term. The Dirac form factor $F_1$, the off-shell vertex and feedback from the screened gauge propagator are separate parts of the problem (DS-B99l).

## One-loop projection and regulator removal

<!-- CLAIMS: C-003 -->
Assign Feynman parameters $x,y$ to the two internal fermion lines and $z=1-x-y$ to the photon. Set $u=x+y$. With an intermediate shift-invariant ultraviolet regulator, shift the loop by $xp'+yp$. After rotating the shifted loop momentum to Euclidean coordinates, the combined denominator is governed by $\mathcal D=m^2u^2+sxy+\lambda^2z$. Let $a=(1-x)p'-yp$ and $b=(1-y)p-xp'$. Terms even and quadratic in the shifted loop momentum contribute to $\gamma^\mu$ after angular integration. The remaining numerator is $\gamma^\alpha(\slashed a+m)\gamma^\mu(\slashed b+m)\gamma_\alpha$, where $\slashed a=\sum_\mu\gamma^\mu a_\mu$. Gamma contraction reduces it to $-2\slashed b\gamma^\mu\slashed a+4m(a^\mu+b^\mu)I_4-2m^2\gamma^\mu$. Using $\bar U(p')\slashed p'=m\bar U(p')$ and $\slashed p\,U(p)=m U(p)$ for external spinors $U(p)$ and $\bar U(p')$ and symmetrizing $x,y$, the coefficient of $(p+p')^\mu I_4$ is $2m u z$. The symbolic replay checks this projection at exact Breit-frame momenta with opposite spatial momenta (DS-B99l).

<!-- CLAIMS: C-004 -->
For the charge-stripped one-loop correction the radial momentum integration contributes $-g^2/(16\pi^2\mathcal D)$ times that numerator, including the Feynman-parameter factor of two. The on-shell Gordon identity expresses $i\sigma^{\mu\nu}q_\nu/(2m)$ as $\gamma^\mu-(p+p')^\mu/(2m)$ between the spinors. This yields the Pauli coefficient (DS-B99l).

<!-- CLAIMS: C-005 -->
$$
 F_2(-s;\lambda)=\frac{g^2}{4\pi^2}
   \int_0^1 dx\int_0^{1-x}dy\,
   \frac{m^2(x+y)(1-x-y)}
        {m^2(x+y)^2+sxy+\lambda^2(1-x-y)} .
$$

<!-- CLAIMS: C-006 -->
Only the inverse third power of the shifted Euclidean denominator enters this coefficient, which has a convergent ultraviolet loop integral. To remove the photon mass, use $x=u t$, $y=u(1-t)$ with $0\le u,t\le1$, so the triangle measure is $u\,du\,dt$. The normalized integrand for $8\pi^2 F_2/g^2$ is bounded by $2(1-u)$ for every $s,\lambda^2\ge0$. At $\lambda=0$ the $u$ integral is elementary. Dominated convergence gives the closed expression (DS-B99l).

<!-- CLAIMS: C-007 -->
$$
 \frac{8\pi^2}{g^2}F_2(-s;0)
   =\int_0^1\frac{m^2\,dt}{m^2+s\,t(1-t)}
   =\frac{4m^2}{\sqrt{s}\sqrt{s+4m^2}}\,
           \operatorname{arsinh}\!\left(\frac{\sqrt{s}}{2m}\right)
 \quad (s>0).
$$

<!-- CLAIMS: C-008 -->
Its continuous value at $s=0$ is one. The integral decreases strictly with $s$ and is positive at every finite spacelike transfer. At large $s$ it decays as $2m^2\log(s/m^2)/s$ in the same normalization (DS-B99l).

## Benchmarks and relation to screening

<!-- CLAIMS: C-009 -->
In units $m=1$, the normalized Pauli coefficients are about $1$, $0.860817881928$, $0.623225240140$, and $0.322806705723$ at $s=0,1,4,16$. At $s=4$ and $\lambda=0.2$, the normalized value is about $0.423747376874$. Rust checks the double parameter integral against the zero-photon-mass closed form and evaluates the mass regulator sequence. Wolfram checks the projected Dirac numerator and performs independent adaptive quadrature (DS-B99l).

<!-- CLAIMS: C-010 -->
![Pauli form factor at zero photon mass and a positive regulator mass (DS-B99l).](sl2_dirac_pauli_form_figure.pdf)

<!-- CLAIMS: C-011 -->
This gives a regulator-free loop correction to one transverse form factor at all spacelike transfers of the on-shell reference. Feeding the transverse inverse from DS-B99k back into the loop would require a prescription for its positive-Euclidean-momentum zero and a corresponding self-consistent vertex equation. Its given local matching prescription cannot be treated as a positive propagator over the complete Euclidean loop domain. The full off-shell microscopic vertex and the coupled SL2 gap remain open (DS-B99k, DS-B99l).
