# Removing the lapse and shift cutoffs together on regular SL2 lattice patches

## The coefficient of the positive lapse

<!-- CLAIMS: C-001 -->
Use a periodic four-dimensional lattice of spacing $h$ with $N\ge2$ sites in each direction and $V=N^4$. In time gauge, write the coframe as a block matrix $E=(s,\boldsymbol\beta^{\mathsf T};0,B)$, with $s>0$, $\boldsymbol\beta\in\mathbb R^3$, and $B$ a real spatial block of positive determinant. The lapse is $s$, the proper length of the time column per unit coordinate length. The shift consists of the time components $\boldsymbol\beta$ of the spatial columns. Factoring the local boost orbit out of coframe Lebesgue density gives $s^3\,ds\,d^3\beta\,d^9B$. Every link is an $\mathrm{SL}(2,\mathbb C)$ transporter with invariant group density. Work in the pure curvature action with vanishing cosmological term and no matter (DS-G97f, DS-G98g).

<!-- CLAIMS: C-002 -->
For a face in directions $\mu<\nu$, let $P_{\mu\nu}$ be the plaquette transporter and $L(P_{\mu\nu})$ its Lorentz matrix. Define the spatial rotation vector $\rho_{\mu\nu}=(R_{23},-R_{13},R_{12})$, where $R_{ab}=L(P_{\mu\nu})^a{}_b-L(P_{\mu\nu})^b{}_a$ for spatial frame indices. Let $B_k$ be spatial column $k$ and $\epsilon_{ijk}$ the antisymmetric symbol with $\epsilon_{123}=1$. Expanding the signed complementary minors of $E$, the action takes the form $S=S_0+\gamma\sum_x(\boldsymbol\beta(x)\cdot G(x)+s(x) H(x))$, where $\gamma=h^2/(2\kappa)>0$ for gravitational coupling $\kappa$, and $S_0$ is independent of the lapse and shift. The coefficients are

<!-- CLAIMS: C-003 -->
$$
 G_j=\sum_{i,k=1}^3\epsilon_{ijk}\rho_{0i}\cdot B_k,\qquad
 H=\sum_{1\le i<j\le3}\sum_{k=1}^3\epsilon_{ijk}\rho_{ij}\cdot B_k.
$$

<!-- CLAIMS: C-004 -->
The shift comes from spatial frame indices on time-space faces. The lapse comes from spatial frame indices on spatial faces, for which the complementary coordinate columns are $0$ and $k$. Their contribution has the coframe factor $sB_k$. The time-frame curvature terms do not contain either lapse or shift because their minors delete the coframe time row (DS-G98f, DS-G98g).

## The lapse is a boundary-value distribution

<!-- CLAIMS: C-005 -->
For a real variable $y$, damping the positive lapse by $e^{-\delta s}$ with $\delta>0$ gives the exact transform $\int_0^\infty s^3 e^{-\delta s+iys}\,ds=6/(y+i\delta)^4$. As a distribution on smooth test functions it tends to $6\,\operatorname{Pf}(y^{-4})+i\pi\delta_0^{(3)}(y)$. Here $\delta_0^{(3)}$ is the third distributional derivative of the Dirac delta, and $\operatorname{Pf}(y^{-4})$ is the finite part defined as minus one sixth of the third derivative of the principal value of $1/y$. Differentiating the boundary-value identity $(y+i0)^{-1}=\operatorname{PV}(1/y)-i\pi\delta_0(y)$ three times gives the sign and coefficient. In the action the argument is $y=\gamma H$. Thus the lapse does not have the Fourier transform of an unrestricted multiplier. Its range and factor $s^3$ are both essential (DS-G98g).

<!-- CLAIMS: C-006 -->
Suppose the remaining observable is smooth, independent of lapse and shift, and compactly supported in a region where the link derivative of $(G,H)$ has rank $4V$. Use a partition of unity and take $(\gamma G,\gamma H)$ as the first $4V$ coordinates in each chart. Upon integrating the other coordinates, the resulting test density is smooth and compactly supported. Its Fourier transform in those first coordinates decays faster than every power of frequency, since repeated integration by parts differentiates a smooth compactly supported function. Therefore the remaining integral over $\boldsymbol\beta\in\mathbb R^{3V}$ and $s\in(0,\infty)^V$, with polynomial weight $\prod_x s_x^3$, is absolutely integrable after that transform. Uniformly bounded positive regulator factors tending to one in the lapse and shift variables may now be removed by dominated convergence, including with independent rates. This establishes a joint distributional limit on those compact patches, with all link variables present (DS-G98g).

## Rank of the joint constraint map

<!-- CLAIMS: C-007 -->
At identity links a first-order boost has only time–space entries. The spatial rotation vector of the face is, to first order, $D_\mu A_{\nu}-D_\nu A_\mu$ in a common normalization. The three-vector $A_\mu$ describes an infinitesimal spatial rotation on a link and $D_\mu$ is the forward lattice difference. At $B=I_3$, let $d_\mu=e^{ip_\mu}-1$ be its Fourier symbol. The joint Fourier constraint values obey $d_0 H+\sum_j d_j G_j=0$ from the antisymmetry of the spatial symbol. When $d_0\ne0$ the three shift rows are independent and determine the lapse row. When $d_0=0$ and the spatial symbol is nonzero, the rank-two shift map acts on $A_0$, and the lapse adds one independent row acting on spatial links. The all-zero mode has rank zero. This gives total rank $3(N^4-1)$ for the constant coframe (DS-G98f, DS-G98g).

<!-- CLAIMS: C-008 -->
For variable coframes the accompanying code constructs a positive diagonal $B$ at each of the sites, with entries in $\{4,5,6\}$ from a specified deterministic integer sequence, and exact signed forward-difference coefficients. At $N=2,3,4$, the ranks found in Rust modulo the prime $101$ are the full row counts $64,324,1024$. A full-row-rank integer matrix modulo a prime has a maximal minor nonzero over the reals. Wolfram independently builds the matrix and finds the full ranks $64,324$ over the rationals for sizes two and three. At identity links all plaquette rotation vectors are zero. Thus there are open full-rank patches around the joint zero set of the joint link and coframe configuration space at each tested size. This is a rank witness at those sizes rather than a uniform lower bound on singular values (DS-G98g).

<!-- CLAIMS: C-009 -->
For a test of the lapse boundary value, use $\varphi(y)=e^{-y^2/2}(1+y/4)$. Performing its Gaussian Fourier transform first gives $\sqrt{2\pi}\int_0^\infty s^3e^{-\delta s-s^2/2}(1+is/4)\,ds$. At $\delta=0$ this is $2\sqrt{2\pi}+3\pi i/4$. Wolfram checks the direct complex-denominator integral at positive $\delta$ and the analytic limit. The imaginary part checks the sign associated with the restriction $s>0$ (DS-G98g).

<!-- CLAIMS: C-010 -->
![The positive lapse transform paired with a fixed smooth test as its damping tends to zero (DS-G98g).](sl2_lapse_constraint_figure.pdf)

<!-- CLAIMS: C-011 -->
The remaining integration over the spatial coframe block, large link boosts, rank-deficient regions, and graph refinement require separate estimates (DS-G98g).
