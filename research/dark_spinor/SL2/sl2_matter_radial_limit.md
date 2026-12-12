# Finite-lattice matter after the coframe radial cutoffs are removed

## The densitized Dirac operator

<!-- CLAIMS: C-001 -->
Let $x$ label sites of a finite Lorentzian lattice with spacing $h$, and $E_x$ the time-gauge coframe, with lapse $s>0$, shift $\boldsymbol\beta$ and spatial block $B$ of positive determinant. Set $B=r\widehat B$ with $r>0$ and $\widehat B$ of unit Euclidean matrix norm, and use $u=r\boldsymbol\beta$, $v=rs$, $w=r^2$. These variables give the coframe density $v^3\,d^3u\,dv\,dw\,d\sigma(\widehat B)/2$ after dividing out the boost orbit, with $d\sigma$ spatial shape surface measure. Let $\mathscr J=(\det E)E^{-1}$ be the densitized inverse coframe. It has a coordinate row and a Lorentz-frame column. Direct inversion of the block coframe gives

<!-- CLAIMS: C-002 -->
$$
 \mathscr J=
 \begin{pmatrix}
  w^{3/2}\det\widehat B&-\sqrt w\,\det\widehat B\,u^{\mathsf T}\widehat B^{-1}\\
  0&v\sqrt w\,\det\widehat B\,\widehat B^{-1}
 \end{pmatrix},
 \qquad \det E=vw\det\widehat B.
$$

<!-- CLAIMS: C-003 -->
These entries have polynomial growth in $u,v,\sqrt w$, and extend finitely to $w=0$ at fixed shape (DS-G98h, DS-B99j).

<!-- CLAIMS: C-004 -->
For definiteness, use a nearest-neighbour vector-charged Dirac discretization with an edge term rooted at the starting site. Write $\psi_x$ and $\bar\psi_x$ for independent Grassmann spinor variables, whose products anticommute, and let $T_{xy}$ be the Lorentz spin transporter from $y$ to $x$. Let $\gamma^a$ be Dirac matrices satisfying $\{\gamma^a,\gamma^b\}=2\operatorname{diag}(1,-1,-1,-1)^{ab}I_4$, with $I_4$ the four-dimensional identity. For a positively oriented link $\ell=(x,y)$ in direction $\mu$, put $J_{x,\mu}=\sum_a\mathscr J_x^\mu{}_a\gamma^a$ and give the forward term $\bar\psi_x J_{x,\mu}T_{xy}e^{iA_\ell}\psi_y$ the coefficient $h^3/2$. The reverse term is $-\bar\psi_y T_{xy}^{-1}J_{x,\mu}e^{-iA_\ell}\psi_x$ with the same coefficient. Here $A_\ell$ is an external Abelian link angle, and the charge equals one. The mass term is $m h^4\det E_x\,\bar\psi_x\psi_x$ for mass $m$. Use $D(A)$ for the matrix in the fermion Gaussian $e^{-\bar\psi D(A)\psi}$, with the overall Lorentzian phase of the fermion action included in its coefficients. This specified finite lattice operator fixes the example and its transformation law (DS-B99j).

## Removing the radial cutoffs in matter insertions

<!-- CLAIMS: C-005 -->
Choose a smooth compactly supported test of the coframe shapes and links on a patch where the derivative in link variables of the $5V$ pure curvature coefficients $(G,H,C)$ has full rank. Here $V$ is the number of sites, $G$ is the three-vector multiplying $u$, $H$ multiplies $v$, and $C$ multiplies $w$ in the pure curvature phase. With fixed cosmological constant the remaining volume phase is proportional to $v w\det\widehat B$ at each site. Its modulus is one. Use the curvature coefficients as coordinates while retaining the shape coordinates. The coefficient of any fixed Grassmann source monomial in the finite fermion integral is a finite sum of radial monomials with smooth coefficients in the compact chart. The curvature and cosmological phases multiply that polynomial. The same holds when taking a fixed number of external link-angle derivatives or inserting a pair source with fixed or radially polynomial coefficients, meaning a source multiplying two Grassmann fields. For a pair source, the Grassmann Gaussian is evaluated as a Pfaffian, the polynomial whose square is the determinant of the antisymmetric matrix in the quadratic Grassmann action (DS-G98h, DS-B99j).

<!-- CLAIMS: C-006 -->
On each term integrate in the curvature coordinates first. Its Fourier transform decays faster than every power in the radial variables by repeated integration by parts. This dominates the polynomial fermion coefficient and the factor $\prod_x v_x^3$. Hence the radial cutoff removal survives for each coefficient of the finite-lattice matter generating functional and for the indicated probe derivatives. In particular the partition function term is the geometry integral of $\det D$. The two-point numerator at zero source is the geometry integral of $\operatorname{adj}D$, the matrix of transposed signed minors. Higher source numerators are signed complementary minors of $D$. All such numerators are polynomial in $D$ at fixed lattice size, so this step does not require excluding configurations on which $D$ has a zero eigenvalue (DS-B99j).

## Finite-lattice response equations

<!-- CLAIMS: C-007 -->
Denote the resulting geometry integral by $\mathcal I$, and let $Z[A]=\mathcal I(\det D(A))$. On a gauge choice for the spin components, or with covariantly transformed spinorial sources, define their integrated propagator $S[A]=\mathcal I(\operatorname{adj}D(A))/Z[A]$ whenever $Z[A]\ne0$. Its inverse defines the amputated current vertex $\Gamma_\ell=\partial S[A]^{-1}/\partial A_\ell$ wherever $S[A]$ is invertible. Amputation means removing the propagator factors on the two external fermion legs. Define the matter contribution to the background response as $\Pi_{\ell r}=\partial^2\log Z[A]/(\partial A_\ell\partial A_r)$. The pure-gauge inverse and its sign convention must be specified separately when using this response for screening (DS-B99j).

<!-- CLAIMS: C-008 -->
For a site function $\chi_x$, set $A_{xy}\mapsto A_{xy}+\chi_x-\chi_y$. The operator transforms as $D\mapsto g Dg^{-1}$ for the diagonal matrix $g_{xx}=e^{i\chi_x}$. The transformation holds for every geometry. The determinant is invariant and the adjugate transforms by the same conjugation, so integration preserves the covariance of $S$ and the gauge invariance of $Z$. Differentiation gives the lattice Ward equation $\sum_{\ell=(x,y)}(\chi_x-\chi_y)\Gamma_\ell=i[\chi,S^{-1}]$. Here the commutator is $[\chi,S^{-1}]=\chi S^{-1}-S^{-1}\chi$. The geometry test is independent of the Abelian background. The equation holds for any site function and therefore for every Fourier transfer when periodic Fourier modes are used. A finite lattice translation average of the test density, if desired, preserves the compact patch hypotheses and gives translation-invariant operators. Background derivatives include both variations of a fermion propagator and variations of its determinant weight. In particular the Hessian of $\log Z$ is formed from derivatives of the integrated determinant via $Z_{\ell r}/Z-Z_\ell Z_r/Z^2$. This form retains the connected current fluctuation from geometry averaging and the second derivative contact of the link exponential (DS-B99j).

## A radial hopping replay

<!-- CLAIMS: C-009 -->
For a numerical example, use a one-component four-site periodic ring with common lapse and radial variables. Couple the directed cyclic shift $T_\theta$ to a uniform link phase $\theta/4$, where $\theta$ is the total angle around the ring. Take the operator $D=m_\star vw I+t_\star v\sqrt w(T_\theta-T_\theta^\dagger)$ with $m_\star=t_\star=1$. Pair the two radial variables with the Gaussian transform $e^{-(v^2+w^2)/2}$ and weight $v^3$, with zero cosmological phase. This tests the cofactor method on a finite hopping matrix. Let $M_a=\int_0^\infty z^a e^{-z^2/2}dz$ be a Gaussian moment. The determinant integrated over the two radial variables is $M_7[M_4+4M_3+2M_2(1-\cos\theta)]$. The holonomy response $\partial_\theta^2\log Z$ at $\theta=0$ is about $0.213149706591$. Integrating the Fourier cofactors at zero holonomy gives $S_{k=0}\simeq0.233573996206$ and $S_{k=\pi/2}\simeq0.066609283310-0.102956155337i$, where $k$ is the Fourier momentum. All four momenta are archived. Rust integrates mapped radial moments. Wolfram evaluates the determinant and the moments independently (DS-B99j).

<!-- CLAIMS: C-010 -->
![Partition and background holonomy response of the four-site radial hopping example (DS-B99j).](sl2_matter_radial_limit_figure.pdf)

<!-- CLAIMS: C-011 -->
This proves local cutoff removal for specified finite-lattice fermion numerators and establishes their response formulas. Obtaining a microscopic gap still requires the unrestricted coupled law under refinement, a defined renormalized pair interaction and vacuum, and control of the resulting inverse Nambu propagator in which particle and hole components are represented together (DS-B99j).
