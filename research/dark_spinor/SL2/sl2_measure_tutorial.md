# From parallel transport to the SL2 coframe marginal

## Points, vectors, frames, and coframes

<!-- CLAIMS: C-001 -->
Spacetime is modeled as a smooth four-dimensional space $M$. A **coordinate chart** assigns four real numbers $x^\mu$, $\mu=0,1,2,3$, to each point in a neighborhood. A **tangent vector** at a point $x$ is the velocity of a smooth curve through $x$. In coordinates its components are the derivatives of the four coordinates along the curve. Two curves through $x$ represent the same vector if those derivatives agree at $x$. All such vectors at $x$ form its tangent space $T_xM$. A **fiber** is the vector space of a specified kind attached to a point. The tangent space is the vector fiber. A vector field assigns one vector to each point, so its values at two points lie in different fibers (DS-G97y).

<!-- CLAIMS: C-002 -->
A **frame** at $x$ is an ordered basis $e_a(x)$ of $T_xM$, with $a=0,1,2,3$. Its **coframe** is the dual basis of linear functionals $e^a(x)$, characterized by $e^a(e_b)=\delta^a_b$. The Kronecker delta $\delta^a_b$ is one when $a=b$ and zero otherwise. A linear functional on tangent vectors is a **one-form**. In coordinates $dx^\mu$ returns the $\mu$th coordinate component of a vector. The invertible coframe matrix appears in

<!-- CLAIMS: C-003 -->
$$
 e^a=\sum_\mu e^a{}_\mu\,dx^\mu,\qquad V^a=e^a(V)=\sum_\mu e^a{}_\mu V^\mu.
$$

<!-- CLAIMS: C-004 -->
Here $V^\mu$ are the coordinate components of $V$, and $V^a$ are its frame components. This describes one vector at one point in two bases (DS-G97s, DS-G97y).

<!-- CLAIMS: C-005 -->
A **Lorentzian metric** is a nondegenerate symmetric bilinear form on each tangent space. It takes two tangent vectors and returns a scalar linearly in each. Nondegeneracy means that the zero vector is the only vector whose metric pairing with every vector is zero. In an orthonormal Lorentz frame the matrix of this form is $\eta=\operatorname{diag}(1,-1,-1,-1)$, with the first direction timelike and the other three spacelike. The coordinate metric is

<!-- CLAIMS: C-006 -->
$$
 g_{\mu\nu}=\sum_{a,b}\eta_{ab}e^a{}_\mu e^b{}_\nu.
$$

<!-- CLAIMS: C-007 -->
For a positively oriented coframe the invariant volume is $\det(e)\,d^4x$, with $d^4x$ the coordinate volume. The determinant converts between the coordinate and frame volume elements. On a lattice, a discrete array of spacetime points, $E$ denotes the collection of coframes at all sites (DS-G97s, DS-G97y).

## Transport, a connection, and parallel transport

<!-- CLAIMS: C-008 -->
A **path** is a parametrized curve $\gamma(t)$ joining two points. A **transport map along the path** is a linear map from the fiber at the initial point to the fiber at the final point. A connection specifies **parallel transport**, a particular way to choose these invertible maps consistently along paths. Its transport along the reverse path is the inverse map. Once a frame is chosen at each point of a neighborhood, the connection is represented by matrices $A_\mu(x)$, one for each coordinate direction. These matrices give the correction needed to compare components at nearby points (DS-G97y).

<!-- CLAIMS: C-009 -->
For components $v(t)$ of a vector along the path, set $A_t=\sum_\mu\dot\gamma^\mu(t)A_\mu(\gamma(t))$, with $\dot\gamma^\mu=d\gamma^\mu/dt$. The **covariant derivative along the path** is $D_tv=dv/dt+A_tv$. The components are parallel transported if

<!-- CLAIMS: C-010 -->
$$
 D_tv=0,\qquad \frac{dv}{dt}=-A_t v.
$$

<!-- CLAIMS: C-011 -->
In this equation each connection matrix acts on the components of the vector being transported. The solution of this linear differential equation for each initial value defines a linear map $P_\gamma$ between the endpoint fibers. If $\gamma_2$ follows $\gamma_1$, the map for the piecewise path is $P_{\gamma_2}P_{\gamma_1}$. Thus the rightmost matrix acts first (DS-G97y).

<!-- CLAIMS: C-012 -->
Consider an ordinary flat plane with its usual flat connection. In a fixed Cartesian basis the parallel transport of $(1,0)$ keeps those components constant along the path. Now choose a basis whose two columns are $(\cos\theta,\sin\theta)$ and $(-\sin\theta,\cos\theta)$, with a varying angle $\theta$. Call this change-of-basis matrix $B(\theta)$. The same vector has components $B^{-1}(1,0)^{\mathsf T}=(\cos\theta,-\sin\theta)^{\mathsf T}$ in the moving basis, where the superscript $\mathsf T$ denotes transpose. These components are $(0,-1)$ at a quarter-turn. With $\theta$ as the path parameter the connection matrix in the moving basis is $B^{-1}dB/d\theta$. It cancels the ordinary derivative of the moving components in the parallel-transport equation (DS-G97y).

<!-- CLAIMS: C-013 -->
![The same parallel vector with two different sets of basis components in a flat plane.](sl2_measure_tutorial_frames.pdf)

<!-- CLAIMS: C-014 -->
A **change of local frame**, also called a frame gauge transformation, changes components by an invertible matrix $G(x)$. For the change $v'(x)=G(x)v(x)$, differentiating gives the following rules for the connection, covariant derivative, and transport:

<!-- CLAIMS: C-015 -->
$$
 \begin{aligned}
 A'_\mu&=G A_\mu G^{-1}-(\partial_\mu G)G^{-1},\\
 D'_t v'&=G D_t v,\qquad P'_\gamma=G(y)P_\gamma G(x)^{-1}.
 \end{aligned}
$$

<!-- CLAIMS: C-016 -->
Here $\partial_\mu$ is a coordinate derivative, and $x$ and $y$ are the initial and final points. The equation for parallel transport is independent of the choice of frames (DS-G97y).

## What a spinor is and how vectors transform

<!-- CLAIMS: C-017 -->
A **representation** assigns an invertible linear map to each element of a group so that group multiplication agrees with composition of the linear maps. A **spinor** is an element of a complex vector space carrying a spin representation. Locally the two components of a left Weyl spinor form a column in $\mathbb C^2$. In the SL2 Lorentz sector a frame change $G_{\rm s}$ acts on this column by $\psi\mapsto G_{\rm s}\psi$, where $\mathrm{SL}(2,\mathbb C)$ is the group of complex $2\times2$ matrices of determinant one. The other Weyl representation used here transforms by $(G_{\rm s}^\dagger)^{-1}$, where $\dagger$ means conjugate transpose. A Dirac spinor is a pair of these two Weyl components, and the action on its four components is $\operatorname{diag}(G_{\rm s},(G_{\rm s}^\dagger)^{-1})$. These are rules for the local spinor fibers. Using them globally requires a spin structure: compatible lifts of Lorentz changes of frame on overlapping neighborhoods to spin frame changes, with compositions preserved (DS-G97b, DS-G97y).

<!-- CLAIMS: C-018 -->
To express a four-vector in the same matrix language, define the Pauli matrices $\sigma_1=\bigl(\begin{smallmatrix}0&1\\1&0\end{smallmatrix}\bigr)$, $\sigma_2=\bigl(\begin{smallmatrix}0&-i\\i&0\end{smallmatrix}\bigr)$, and $\sigma_3=\bigl(\begin{smallmatrix}1&0\\0&-1\end{smallmatrix}\bigr)$, with $i^2=-1$. The vector with real frame components $v^a$ is represented by the Hermitian matrix $H(v)=v^0 I_2+\sum_{j=1}^3 v^j\sigma_j$. A Hermitian matrix equals its conjugate transpose, and $I_2$ is the two-dimensional identity. The matrix determinant is $(v^0)^2-\sum_{j=1}^3(v^j)^2$. Under the spin frame change $G_{\rm s}$, the vector transforms by

<!-- CLAIMS: C-019 -->
$$
 H(v)\longmapsto G_{\rm s} H(v) G_{\rm s}^\dagger .
$$

<!-- CLAIMS: C-020 -->
This is a linear map on the four real vector components and preserves the determinant. Denote its Lorentz matrix by $L(G_{\rm s})$ (DS-G97b, DS-G97y). It preserves the metric form $\eta$ and satisfies $L(G_1G_2)=L(G_1)L(G_2)$. The kernel is the set of spin matrices whose induced vector action is the identity. It consists of $I_2$ and $-I_2$. Indeed, if the map fixes every Hermitian $H$, its action on $I_2$ forces $G_{\rm s}G_{\rm s}^\dagger=I_2$, and its action on the Pauli matrices forces $G_{\rm s}$ to be scalar. The determinant-one condition then gives exactly the two signs (DS-G97b, DS-G97y).

<!-- CLAIMS: C-021 -->
For example, $G_{\rm s}(\theta)=\operatorname{diag}(e^{-i\theta/2},e^{i\theta/2})$ gives the spatial rotation through angle $\theta$ in the $1$–$2$ plane. Acting on $H=\sigma_1$ gives $\cos\theta\,\sigma_1+\sin\theta\,\sigma_2$. At $\theta=2\pi$ the vector rotation is the identity and the spin rotation is $-I_2$. At $\theta=4\pi$ the spin rotation is $I_2$. These statements concern a continuously lifted rotation of frames. The example is a comparison of transformation rules (DS-G97b, DS-G97y).

<!-- CLAIMS: C-022 -->
A **spin connection** is a connection on the spinor fibers. In this SL2 formulation it uses complex $2\times2$ matrices with zero trace $A_\mu$ in the left Weyl transport equation. For the corresponding vector, the covariant derivative written in Hermitian matrix form is

<!-- CLAIMS: C-023 -->
$$
 D_t H=\frac{dH}{dt}+A_tH+H A_t^\dagger.
$$

<!-- CLAIMS: C-024 -->
Indeed, if $P$ solves $dP/dt=-A_tP$ with $P=I_2$ initially, differentiating $P H_{\rm initial} P^\dagger$ gives the vector equation $D_tH=0$. The spinor transport is multiplication by $P$, and the vector transport is the induced action by $L(P)$. Tracelessness of $A_t$ keeps $\det P=1$ because $(d/dt)\det P=-\operatorname{tr}(A_t)\det P$, where $\operatorname{tr}$ is the sum of diagonal entries (DS-G97b, DS-G97y).

## What a lattice link does

<!-- CLAIMS: C-025 -->
A **lattice link** is the transport map assigned to an oriented edge between two neighboring sites. Use the archived convention $U_{x\mu}$ for the matrix that maps a spinor from $y=x+h\hat\mu$ back to $x$, where $h$ is the lattice spacing and $\hat\mu$ is the unit coordinate direction. In the opposite direction the map is $U_{x\mu}^{-1}$. If a smooth continuum connection is given, such a matrix can be obtained by solving the parallel transport equation along that edge. In the independent SL2 lattice formulation, the group matrices are variables integrated over with the coframes. For a tangent vector at $y$, apply $e(y)$ to obtain frame components, then $L(U_{x\mu})$ for vector transport, then $e(x)^{-1}$ to return to coordinate components at $x$. The coordinate transport is therefore $e(x)^{-1}L(U_{x\mu})e(y)$. The transport of a left Weyl spinor is multiplication by $U_{x\mu}$ in its spin frames (DS-G97b, DS-G97s, DS-G97y).

<!-- CLAIMS: C-026 -->
A **plaquette** is the elementary square with corners $x$, $x+h\hat\mu$, $x+h\hat\mu+h\hat\nu$, and $x+h\hat\nu$. The **holonomy** is the transport map around a closed path, acting on the fiber of its starting point. In the archived convention the plaquette holonomy at $x$ is

<!-- CLAIMS: C-027 -->
$$
 P_{x,\mu\nu}=U_{x\mu}\,U_{x+h\hat\mu,\nu}\,
 U_{x+h\hat\nu,\mu}^{-1}\,U_{x\nu}^{-1}.
$$

<!-- CLAIMS: C-028 -->
Read from right to left: first move along $+\hat\nu$, then $+\hat\mu$, then $-\hat\nu$, then $-\hat\mu$. Changing spin frames independently at the corners transforms an edge from $y$ to $x$ by $G(x)U_{x\mu}G(y)^{-1}$. The intermediate frame changes cancel in the product, leaving $P\mapsto G(x)P G(x)^{-1}$. Thus its trace is **gauge invariant**, meaning independent of those choices of spin frames (DS-G97s, DS-G97y).

<!-- CLAIMS: C-029 -->
![The plaquette path and the order of the four transport factors.](sl2_measure_tutorial_plaquette.pdf)

<!-- CLAIMS: C-030 -->
For an explicit example, take both backward $\mu$ links equal to $A=\bigl(\begin{smallmatrix}1&1\\0&1\end{smallmatrix}\bigr)$, and both backward $\nu$ links equal to $B=\bigl(\begin{smallmatrix}1&0\\1&1\end{smallmatrix}\bigr)$. The unit-determinant matrices $A$ and $B$ do not commute. Their plaquette product is $ABA^{-1}B^{-1}=\bigl(\begin{smallmatrix}3&-1\\1&0\end{smallmatrix}\bigr)$. The spinor $(1,0)^{\mathsf T}$ comes back as $(3,1)^{\mathsf T}$. The unit future vector, represented by $I_2$, comes back as $\bigl(\begin{smallmatrix}10&3\\3&1\end{smallmatrix}\bigr)$ in the Hermitian representation. This new matrix still has determinant one, its preserved squared Lorentz length (DS-G97y).

<!-- CLAIMS: C-031 -->
**Curvature** measures the leading effect of parallel transport around an infinitesimal loop. For a smooth connection let

<!-- CLAIMS: C-032 -->
$$
 F_{\mu\nu}=\partial_\mu A_\nu-\partial_\nu A_\mu+[A_\mu,A_\nu],\qquad
 [A_\mu,A_\nu]=A_\mu A_\nu-A_\nu A_\mu.
$$

<!-- CLAIMS: C-033 -->
Writing the coordinate covariant derivative as $D_\mu=\partial_\mu+A_\mu$, the commutator $[D_\mu,D_\nu]$ acts by multiplication by $F_{\mu\nu}$. Expanding the solution of the transport equation and inverting the forward map gives the backward edge matrix $U_{x\mu}=I_2+hA_\mu(x)+\frac{h^2}{2}(\partial_\mu A_\mu(x)+A_\mu(x)^2)+O(h^3)$, with a fixed direction $\mu$ and no sum. For smooth backward edge transports on a coordinate square, the product in the chosen convention is $P_{x,\mu\nu}=I_2+h^2F_{\mu\nu}(x)+O(h^3)$. The error notation means that the remaining matrix entries are bounded in magnitude by a constant times $h^3$ for small $h$. Terms of order $h$ cancel. The change of the connection across the square supplies the two derivatives, while multiplication of the order-$h$ matrices supplies the commutator. The discrete gravitational action uses the plaquette's Lorentz image for curvature and the coframes for converting the indices and weighting the volume. Let $U$ denote the whole array of lattice links (DS-G97s, DS-G97y).

## The coupled measure and the coframe marginal

<!-- CLAIMS: C-034 -->
A **configuration** is a choice of all values of $(E,U)$. A **measure** assigns weights to sets of configurations and is countably additive, meaning the weight of a countable disjoint union is the sum of the weights. A **probability measure** has nonnegative weights and total weight one. An **observable** is a function of a configuration, and its expectation is the integral of that function against the measure. A **coupled measure** here is the joint measure on the complete configurations $(E,U)$. For a probability law the two arrays are independent when the joint measure factors into their separate laws. A rule for weighting configurations that depends on both arrays can generate correlations even when the starting probability is a product (DS-G97s, DS-G97w).

## Marginalization by summing or integrating

<!-- CLAIMS: C-035 -->
Suppose there are finitely many coframe and link values, with joint probability $p(E,U)$. If we observe only the coframe, we add the probabilities of every link value that could have accompanied it. Thus $p_E(E)=\sum_U p(E,U)$. An observable $O(E)$ that uses only the coframe obeys

<!-- CLAIMS: C-036 -->
$$
 \sum_{E,U}O(E)p(E,U)=\sum_E O(E)p_E(E).
$$

<!-- CLAIMS: C-037 -->
Here the subscript $E$ indicates the variable retained. When the matrices vary continuously, sums are replaced by integrals against the chosen measure. The measure on the retained variable is called the **marginal**. Formally, for any allowed set $\mathcal A$ of coframes, the coframe marginal is $\mu_E(\mathcal A)=\mu(\{(E,U):E\in\mathcal A\})$. This definition also works for complex weights. The same coframe marginal can arise from different joint measures, so mixed observables involving $U$ need the joint measure itself (DS-G97w).

## Continuous example with positive weights

<!-- CLAIMS: C-038 -->
Let $X$ and $Y$ be real numbers that serve as simplified stand-ins for one geometry variable and one connection variable. Start from independent weights proportional to $\exp[-(2x^2+y^2)/2]$. Here $x$ and $y$ are possible values of $X$ and $Y$. A density gives the probability of a region by integration over that region. Multiply the reference weight by $e^{-xy}$ and divide by its new total mass. The joint density becomes

<!-- CLAIMS: C-039 -->
$$
 p(x,y)=\frac{1}{2\pi}\exp\left[-\frac{2x^2+2xy+y^2}{2}\right]
       =\frac{1}{2\pi}\exp\left[-\frac{x^2+(y+x)^2}{2}\right].
$$

<!-- CLAIMS: C-040 -->
Completing the square in $y$ separates the part that varies with geometry from the conditional connection distribution. The latter is a unit-variance Gaussian centered at $-x$. At each $x$, integrating the unnormalized factor $\exp[-(y+x)^2/2]$ over $y$ supplies the same factor $\sqrt{2\pi}$. The geometry marginal is a centered Gaussian with variance one. Its density and the general centered Gaussian density of variance $\sigma^2$ are given below (DS-G97x).

<!-- CLAIMS: C-041 -->
$$
 p_X(x)=\frac{\exp(-x^2/2)}{\sqrt{2\pi}},\qquad p_\sigma(x)=\frac{\exp[-x^2/(2\sigma^2)]}{\sqrt{2\pi\sigma^2}}.
$$

<!-- CLAIMS: C-042 -->
For a centered Gaussian with $\sigma^2>0$, the mean is zero and the variance $\sigma^2$ is the expectation of $X^2$. The reference geometry density was $\exp(-x^2)/\sqrt\pi$, with variance $1/2$. The coupling broadens the geometry distribution. The covariance of $X$ and $Y$, defined by $\mathbb E[XY]-\mathbb E[X]\mathbb E[Y]$, is $-1$. This mixed correlation is an additional property of the joint law (DS-G97x).

<!-- CLAIMS: C-043 -->
![A tilted joint Gaussian and the wider geometry marginal obtained by integrating over the vertical coordinate.](sl2_measure_tutorial_gaussian.pdf)

## Oscillatory example with complex weights

<!-- CLAIMS: C-044 -->
An action is a real function of the whole field configuration in the examples here. In a Euclidean calculation one can use the positive factor $\exp(-S_{\rm E})$ for a real Euclidean action $S_{\rm E}$. The Lorentzian calculation uses a metric with one timelike and three spacelike directions and weights configurations by the phase $\exp(iS)$ of a real action $S$, where $i^2=-1$. A phase has absolute value one. Phases can reinforce or cancel when added. For example, the two equal half-weights $\tfrac12 e^{i\pi/3}$ and $\tfrac12 e^{-i\pi/3}$ have real parts $1/4$ and opposite imaginary parts. Their sum is the real number $1/2$. The arrows in the figure show the addition in the complex plane (DS-G97w, DS-G97x).

<!-- CLAIMS: C-045 -->
![At one coframe value the two link contributions have opposite imaginary parts, reducing the total conditional weight.](sl2_measure_tutorial_phase.pdf)

<!-- CLAIMS: C-046 -->
Take two coframes with unit time scale and spatial scales $1$ and $2$. Their spatial metric components $g_{11}$ are $-1$ and $-4$. Give the coframes equal reference probability and allow two equally likely link values at either coframe. At spatial scale $1$ use zero action for both links, so their conditional phase average is $1$. At scale $2$ use opposite actions $\pm\pi/3$, so their conditional phase average is $1/2$. Multiplying by the original coframe probabilities gives unnormalized weights $1/2$ and $1/4$. Dividing by their sum $3/4$ gives the marginal weights $2/3$ and $1/3$. The average of $g_{11}$ changes from $-5/2$ under the reference law to $-2$ under the marginal. Real-time marginals can have complex weights. This example has real marginal weights because its phases come in conjugate pairs (DS-G97w, DS-G97x).

## Reading the SL2 formulas

<!-- CLAIMS: C-047 -->
At fixed nonzero lattice spacing, write $\mathbb P$ for the positive reference law on $(E,U)$ and $\mathbb P_E$ for its coframe marginal. The probability of the links at a specified coframe array is $\mathbb P(dU\mid E)$. Let $F(E)$ be their conditional phase average, $F(E)=\int e^{iS(E,U)}\mathbb P(dU\mid E)$. Let $Z=\int F(E)\mathbb P_E(dE)$ be the sum or integral over the remaining coframes. When $Z\ne0$, the joint and marginal weights are

<!-- CLAIMS: C-048 -->
$$
 d\mu(E,U)=\frac{e^{iS(E,U)}}{Z}\,\mathbb P(dE,dU),\qquad
 d\mu_E(E)=\frac{F(E)}{Z}\,\mathbb P_E(dE).
$$

<!-- CLAIMS: C-049 -->
The coframe marginal is the place to inspect how the links reweight the geometry. The coupled measure is needed to inspect geometry–curvature correlations. Normalization requires the complex number $Z$, so cancellations matter for the existence and stability of both measures (DS-G97s, DS-G97w).

<!-- CLAIMS: C-050 -->
A refinement is a sequence with $h\to0$. Damping is the additional positive factor used to render the reference link integral finite. In this SL2 calculation it contains $e^{-\epsilon_h\cosh r}$ with $\epsilon_h>0$ and boost rapidity $r$, the parameter for a Lorentz boost mixing time and a spatial direction through $\cosh r$ and $\sinh r$. For $\epsilon_h\to0$, consider the SL2 refinement with bare coupling $\kappa_h=\bar\kappa\epsilon_h^{-4}$ and fixed $\bar\kappa>0$. In this refinement, the coframe marginal tends to the prescribed coframe law on each lattice, uniformly in observables bounded by one in absolute value. In the same refinement, the total variation of the marginal of an unscaled plaquette holonomy tends to zero on every compact set. The total variation of a complex measure on a set is the supremum of sums of absolute weights over partitions of that set. It measures size without cancellations. A compact set of holonomies is a closed bounded subset in the matrix coordinates. Thus one can control the geometry marginal while the link degrees of freedom still fail the compact-set control needed for a joint continuum with unscaled holonomies. At fixed bare coupling in the same damping prescription, $Z$ tends to zero and the normalized joint total variation is unbounded along the refinements where it is defined (DS-G97s, DS-G97t, DS-G97u).
