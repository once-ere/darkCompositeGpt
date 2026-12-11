# How to compare fields at different points

<!-- CLAIMS: C-001 -->
A student can write the numbers $(0,1)$ twice and still be describing two different things. The first question to ask is **where does each object live?** We will answer it for tangent vectors on a circle, then for spinors on the SL2 lattice. The last example starts with weights for whole lattice configurations and shows exactly what is kept when the links are integrated out.

## Start with a circle and two arrows

<!-- CLAIMS: C-002 -->
Imagine a bead moving on the unit circle in an ordinary plane. Write its position as $c(\theta)=(\cos\theta,\sin\theta)$, where $\theta$ is the angle measured counterclockwise from the positive horizontal axis. If the angle increases at unit rate, the velocity along the circle is

<!-- CLAIMS: C-003 -->
$$
 \frac{dc}{d\theta}=(-\sin\theta,\cos\theta).
$$

<!-- CLAIMS: C-004 -->
At the right-hand point $p=(1,0)$ the velocity points up and has components $(0,1)$. At the top point $q=(0,1)$ it points left and has components $(-1,0)$. You can check tangency without a picture. Differentiating $c(\theta)\cdot c(\theta)=1$ gives $c(\theta)\cdot c'(\theta)=0$, where the dot is the ordinary plane inner product. The velocity is perpendicular to the radius at its own point (DS-G98a).

<!-- CLAIMS: C-005 -->
![Two tangent lines on the circle and their separate copies in angle and signed speed.](sl2_measure_tutorial_tangent_fibers.pdf)

<!-- CLAIMS: C-006 -->
Pause on the left half of the figure. Move the upward arrow from $p$ to $q$ in the surrounding plane, keeping its two plane components. At $q$ the arrow now points along the radius. Its dot product with $q$ is one. So it would no longer describe an allowed velocity of the bead. This is the simplest reason to record **a base point and a vector** together. The plane lets you copy an arrow to another point, but copying the plane components gave the wrong kind of vector for the circle (DS-G98a).

### What is a fiber?

<!-- CLAIMS: C-007 -->
A **tangent vector** at a point describes the velocity of a smooth curve through that point. All tangent velocities there, including zero and both orientations, form a vector space. For the circle it is a line called $T_pS^1$ at $p$, where $S^1$ denotes the unit circle. This line is the **tangent fiber over $p$**. The word *over* records which point labels the space. A vector in it is a pair such as $(p,(0,1))$. At $q$ we have a different tangent fiber $T_qS^1$. The two fibers have the same dimension, and each permits addition and scalar multiplication of its own velocities. Comparing their vectors requires specifying a map between them (DS-G98a).

<!-- CLAIMS: C-008 -->
Now look at the right half of the figure. Choose increasing angle as the positive direction everywhere on the displayed arc. A velocity is then one number $a$ times $c'(\theta)$. The full record is $(\theta,a)$. The horizontal axis labels points of the circle. Each vertical line represents all the real speeds at that point. Moving **along** a vertical line changes a velocity at the same point. Moving horizontally while keeping $a$ fixed compares velocities at different points by keeping the same signed speed in the chosen tangent bases. The two drawings show the same family of tangent spaces in different ways. In the right-hand drawing the fiber lines represent possible velocities, including negative speeds. Their vertical direction on the paper has no geometric meaning in the original plane (DS-G98a).

<!-- CLAIMS: C-009 -->
A **bundle** is such a family of fibers over a base space, with local coordinates that vary smoothly and tell you how to describe a point and its fiber components together. The **tangent bundle** $TM$ over a smooth space $M$ is the collection of all pairs $(p,V)$ with $V\in T_pM$. A **section** is a choice of one element in each fiber; a vector field is a section of the tangent bundle. A spinor field likewise chooses an element in a spinor fiber at each point. A spinor fiber and a tangent fiber can sit over the same point; they store different objects and have different transformation rules. The spinor rule is introduced after the vector transport example (DS-G97b, DS-G97y, DS-G98a).

<!-- CLAIMS: C-010 -->
**Teach it back.** Ask a reader to draw the two tangent lines and place the same upward arrow at each point. Which of the two arrows is an allowed tangent velocity? Then ask the reader to draw two *copies of the number line* labeled $p$ and $q$. A good explanation separates the label of a fiber from the coordinates used for an element inside it (DS-G98a).

## A frame labels an arrow. A coframe reads its components.

<!-- CLAIMS: C-011 -->
In four-dimensional spacetime, a **coordinate chart** gives four local coordinates $x^\mu$, with $\mu=0,1,2,3$. To make a tangent vector in the chart, differentiate the four coordinates of a curve at the point in question. Two curves through the same point give the same tangent vector when their coordinate derivatives agree. A **frame** at the point is an ordered basis $e_a$ of its tangent space, with $a=0,1,2,3$. A change of frame changes the numbers that describe a fixed vector (DS-G97y, DS-G98a).

<!-- CLAIMS: C-012 -->
A linear map taking a vector to one number is a **covector**. A covector assigned smoothly to each point is a **one-form**. A **coframe** consists of the four dual covectors $e^a$, where $e^a(e_b)=\delta^a_b$. The Kronecker delta is one when the two labels agree and zero otherwise. This equation says how to read basis coefficients: the first coframe covector returns the first coefficient and gives zero on the other basis vectors. If $dx^\mu$ returns the $\mu$th coordinate component, then

<!-- CLAIMS: C-013 -->
$$
 e^a=\sum_\mu e^a{}_\mu\,dx^\mu,\qquad V^a=e^a(V)=\sum_\mu e^a{}_\mu V^\mu .
$$

<!-- CLAIMS: C-014 -->
The numbers $V^\mu$ are coordinate components; $V^a$ are frame components. The matrix $e^a{}_\mu$ takes the first list of numbers to the second (DS-G97s, DS-G97y, DS-G98a).

### Work a coframe out by hand

<!-- CLAIMS: C-015 -->
Use two plane coordinates $x,y$ and choose the covectors $e^1=2\,dx$ and $e^2=dy$. To find the dual frame, ask for a first vector on which $e^1$ returns one and $e^2$ returns zero. Its coordinate components must be $(1/2,0)$. The second vector is $(0,1)$. For the displacement with coordinate components $(1,1)$, the coframe returns $(2,1)$. You can reconstruct the original arrow as two copies of the first basis vector, each a half-unit in the $x$-coordinate, and one copy of the second. The figure lets students count these steps (DS-G98a).

<!-- CLAIMS: C-016 -->
![Reading a displacement in coordinate units and in the units set by a coframe.](sl2_measure_tutorial_coframe_units.pdf)

<!-- CLAIMS: C-017 -->
There is a second use for the coframe. A **metric** gives a scalar pairing of two tangent vectors at the same point. It is linear in each vector, symmetric under exchange, and nondegenerate. Nondegenerate means that only the zero vector pairs to zero with every vector. If the frame in the example is declared orthonormal, the metric in coordinate components is $\operatorname{diag}(4,1)$. It gives the displacement squared length $2^2+1^2=5$. In spacetime the frame metric is instead $\eta=\operatorname{diag}(1,-1,-1,-1)$, with one timelike direction and three spacelike directions. The coordinate metric and volume are obtained from the coframe:

<!-- CLAIMS: C-018 -->
$$
 g_{\mu\nu}=\sum_{a,b}\eta_{ab}e^a{}_\mu e^b{}_\nu,\qquad
 dV=\det(e)\,d^4x .
$$

<!-- CLAIMS: C-019 -->
Here $d^4x$ is coordinate volume and the positive determinant formula assumes a positively oriented coframe. A set of coframes therefore determines local intervals and volumes. On the lattice, a discrete array of sites, let $E$ denote the coframe at every site taken together (DS-G97s, DS-G97y, DS-G98a).

<!-- CLAIMS: C-020 -->
**Teach it back.** Keep the coframe $e^1=2\,dx,\ e^2=dy$ and ask for the frame components of the coordinate displacement $(1/2,-2)$. They are $(1,-2)$. Have the reader reconstruct the displacement from the two frame vectors. The reconstruction tests whether the reader knows what acts on a vector and what is a vector (DS-G98a).

## Transport, a connection, and parallel transport

<!-- CLAIMS: C-021 -->
On the circle we found a basis at each angle. A **path** is a parametrized curve $\gamma(t)$ joining two points. A **transport map along the path** is a linear map from the fiber at the initial point to the fiber at the final point. A connection specifies **parallel transport**, a particular way to choose these invertible maps consistently along paths. Its transport along the reverse path is the inverse map. For example, the prescription of holding signed speed fixed in the unit tangent basis specifies the usual intrinsic parallel transport around an arc of the circle. On a curved surface, two routes between the same points can give different transports. To compute transport on a given route, choose a frame at each point of a neighborhood. The connection is then represented by matrices $A_\mu(x)$, one for each coordinate direction. These matrices give the correction needed to compare components at nearby points (DS-G97y).

<!-- CLAIMS: C-022 -->
For components $v(t)$ of a vector along the path, set $A_t=\sum_\mu\dot\gamma^\mu(t)A_\mu(\gamma(t))$, with $\dot\gamma^\mu=d\gamma^\mu/dt$. The **covariant derivative along the path** is $D_tv=dv/dt+A_tv$. The components are parallel transported if

<!-- CLAIMS: C-023 -->
$$
 D_tv=0,\qquad \frac{dv}{dt}=-A_t v.
$$

<!-- CLAIMS: C-024 -->
The ordinary derivative tells you how the component numbers change. The connection term corrects for how the local basis is being compared along the path. The condition asks that the two changes cancel. The solution of this linear differential equation for each initial value defines a linear map $P_\gamma$ between the endpoint fibers. If $\gamma_2$ follows $\gamma_1$, the map for the piecewise path is $P_{\gamma_2}P_{\gamma_1}$. Thus the rightmost matrix acts first (DS-G97y).

<!-- CLAIMS: C-025 -->
Consider an ordinary flat plane with its usual flat connection. In a fixed Cartesian basis the parallel transport of $(1,0)$ keeps those components constant along the path. Now choose a basis whose two columns are $(\cos\theta,\sin\theta)$ and $(-\sin\theta,\cos\theta)$, with a varying angle $\theta$. Call this change-of-basis matrix $B(\theta)$. The same vector has components $B^{-1}(1,0)^{\mathsf T}=(\cos\theta,-\sin\theta)^{\mathsf T}$ in the moving basis, where the superscript $\mathsf T$ denotes transpose. These components are $(0,-1)$ at a quarter-turn. With $\theta$ as the path parameter the connection matrix in the moving basis is $B^{-1}dB/d\theta$. It cancels the ordinary derivative of the moving components in the parallel-transport equation (DS-G97y).

<!-- CLAIMS: C-026 -->
![The same parallel vector with two different sets of basis components in a flat plane.](sl2_measure_tutorial_frames.pdf)

<!-- CLAIMS: C-027 -->
A **change of local frame**, also called a frame gauge transformation, changes components by an invertible matrix $G(x)$. For the change $v'(x)=G(x)v(x)$, differentiating gives the following rules for the connection, covariant derivative, and transport:

<!-- CLAIMS: C-028 -->
$$
 \begin{aligned}
 A'_\mu&=G A_\mu G^{-1}-(\partial_\mu G)G^{-1},\\
 D'_t v'&=G D_t v,\qquad P'_\gamma=G(y)P_\gamma G(x)^{-1}.
 \end{aligned}
$$

<!-- CLAIMS: C-029 -->
Here $\partial_\mu$ is a coordinate derivative, and $x$ and $y$ are the initial and final points. The equation for parallel transport is independent of the choice of frames (DS-G97y).

### Predict before calculating

<!-- CLAIMS: C-030 -->
In the rotating-frame figure the blue arrow has the same direction in the flat plane in both panels. If the frame turns counterclockwise through a quarter-turn, predict the sign of the component along its second basis vector before evaluating the matrix. It is negative because the second basis vector then points left. This is how to diagnose a sign error in the parallel-transport equation (DS-G97y).

## What a spinor is and how vectors transform

<!-- CLAIMS: C-031 -->
A **representation** assigns an invertible linear map to each element of a group so that group multiplication agrees with composition of the linear maps. A **spinor** is an element of a complex vector space carrying a spin representation. Locally the two components of a left Weyl spinor form a column in $\mathbb C^2$. In the SL2 Lorentz sector a frame change $G_{\rm s}$ acts on this column by $\psi\mapsto G_{\rm s}\psi$, where $\mathrm{SL}(2,\mathbb C)$ is the group of complex $2\times2$ matrices of determinant one. The other Weyl representation used here transforms by $(G_{\rm s}^\dagger)^{-1}$, where $\dagger$ means conjugate transpose. A Dirac spinor is a pair of these two Weyl components, and the action on its four components is $\operatorname{diag}(G_{\rm s},(G_{\rm s}^\dagger)^{-1})$. These are rules for the local spinor fibers. Using them globally requires a spin structure: compatible lifts of Lorentz changes of frame on overlapping neighborhoods to spin frame changes, with compositions preserved (DS-G97b, DS-G97y).

<!-- CLAIMS: C-032 -->
To express a four-vector in the same matrix language, define the Pauli matrices $\sigma_1=\bigl(\begin{smallmatrix}0&1\\1&0\end{smallmatrix}\bigr)$, $\sigma_2=\bigl(\begin{smallmatrix}0&-i\\i&0\end{smallmatrix}\bigr)$, and $\sigma_3=\bigl(\begin{smallmatrix}1&0\\0&-1\end{smallmatrix}\bigr)$, with $i^2=-1$. The vector with real frame components $v^a$ is represented by the Hermitian matrix $H(v)=v^0 I_2+\sum_{j=1}^3 v^j\sigma_j$. A Hermitian matrix equals its conjugate transpose, and $I_2$ is the two-dimensional identity. The matrix determinant is $(v^0)^2-\sum_{j=1}^3(v^j)^2$. Under the spin frame change $G_{\rm s}$, the vector transforms by

<!-- CLAIMS: C-033 -->
$$
 H(v)\longmapsto G_{\rm s} H(v) G_{\rm s}^\dagger .
$$

<!-- CLAIMS: C-034 -->
This is a linear map on the four real vector components and preserves the determinant. Denote its Lorentz matrix by $L(G_{\rm s})$ (DS-G97b, DS-G97y). It preserves the metric form $\eta$ and satisfies $L(G_1G_2)=L(G_1)L(G_2)$. The kernel is the set of spin matrices whose induced vector action is the identity. It consists of $I_2$ and $-I_2$. Indeed, if the map fixes every Hermitian $H$, its action on $I_2$ forces $G_{\rm s}G_{\rm s}^\dagger=I_2$, and its action on the Pauli matrices forces $G_{\rm s}$ to be scalar. The determinant-one condition then gives exactly the two signs (DS-G97b, DS-G97y).

<!-- CLAIMS: C-035 -->
For example, $G_{\rm s}(\theta)=\operatorname{diag}(e^{-i\theta/2},e^{i\theta/2})$ gives the spatial rotation through angle $\theta$ in the $1$–$2$ plane. Acting on $H=\sigma_1$ gives $\cos\theta\,\sigma_1+\sin\theta\,\sigma_2$. At $\theta=2\pi$ the vector rotation is the identity and the spin rotation is $-I_2$. At $\theta=4\pi$ the spin rotation is $I_2$. These statements concern a continuously lifted rotation of frames. Try teaching the half-angle result by following the phase of the first spinor component. At a full physical turn that phase has traveled only halfway around its circle, while the ordinary vector has completed a full turn (DS-G97b, DS-G97y).

<!-- CLAIMS: C-036 -->
A **spin connection** is a connection on the spinor fibers. In this SL2 formulation it uses complex $2\times2$ matrices with zero trace $A_\mu$ in the left Weyl transport equation. For the corresponding vector, the covariant derivative written in Hermitian matrix form is

<!-- CLAIMS: C-037 -->
$$
 D_t H=\frac{dH}{dt}+A_tH+H A_t^\dagger.
$$

<!-- CLAIMS: C-038 -->
Indeed, if $P$ solves $dP/dt=-A_tP$ with $P=I_2$ initially, differentiating $P H_{\rm initial} P^\dagger$ gives the vector equation $D_tH=0$. The spinor transport is multiplication by $P$, and the vector transport is the induced action by $L(P)$. Tracelessness of $A_t$ keeps $\det P=1$ because $(d/dt)\det P=-\operatorname{tr}(A_t)\det P$, where $\operatorname{tr}$ is the sum of diagonal entries (DS-G97b, DS-G97y).

## What a lattice link does

<!-- CLAIMS: C-039 -->
A **lattice link** is the transport map assigned to an oriented edge between two neighboring sites. Use the archived convention $U_{x\mu}$ for the matrix that maps a spinor from $y=x+h\hat\mu$ back to $x$, where $h$ is the lattice spacing and $\hat\mu$ is the unit coordinate direction. In the opposite direction the map is $U_{x\mu}^{-1}$. If a smooth continuum connection is given, such a matrix can be obtained by solving the parallel transport equation along that edge. In the independent SL2 lattice formulation, the group matrices are variables integrated over with the coframes. For a tangent vector at $y$, apply $e(y)$ to obtain frame components, then $L(U_{x\mu})$ for vector transport, then $e(x)^{-1}$ to return to coordinate components at $x$. The coordinate transport is therefore $e(x)^{-1}L(U_{x\mu})e(y)$. The transport of a left Weyl spinor is multiplication by $U_{x\mu}$ in its spin frames (DS-G97b, DS-G97s, DS-G97y).

<!-- CLAIMS: C-040 -->
A **plaquette** is the elementary square with corners $x$, $x+h\hat\mu$, $x+h\hat\mu+h\hat\nu$, and $x+h\hat\nu$. The **holonomy** is the transport map around a closed path, acting on the fiber of its starting point. In the archived convention the plaquette holonomy at $x$ is

<!-- CLAIMS: C-041 -->
$$
 P_{x,\mu\nu}=U_{x\mu}\,U_{x+h\hat\mu,\nu}\,
 U_{x+h\hat\nu,\mu}^{-1}\,U_{x\nu}^{-1}.
$$

<!-- CLAIMS: C-042 -->
Read from right to left: first move along $+\hat\nu$, then $+\hat\mu$, then $-\hat\nu$, then $-\hat\mu$. Changing spin frames independently at the corners transforms an edge from $y$ to $x$ by $G(x)U_{x\mu}G(y)^{-1}$. The intermediate frame changes cancel in the product, leaving $P\mapsto G(x)P G(x)^{-1}$. Thus its trace is **gauge invariant**, meaning independent of those choices of spin frames (DS-G97s, DS-G97y).

<!-- CLAIMS: C-043 -->
![The plaquette path and the order of the four transport factors.](sl2_measure_tutorial_plaquette.pdf)

<!-- CLAIMS: C-044 -->
For an explicit example, take both backward $\mu$ links equal to $A=\bigl(\begin{smallmatrix}1&1\\0&1\end{smallmatrix}\bigr)$, and both backward $\nu$ links equal to $B=\bigl(\begin{smallmatrix}1&0\\1&1\end{smallmatrix}\bigr)$. The unit-determinant matrices $A$ and $B$ do not commute. Their plaquette product is $ABA^{-1}B^{-1}=\bigl(\begin{smallmatrix}3&-1\\1&0\end{smallmatrix}\bigr)$. The spinor $(1,0)^{\mathsf T}$ comes back as $(3,1)^{\mathsf T}$. The unit future vector, represented by $I_2$, comes back as $\bigl(\begin{smallmatrix}10&3\\3&1\end{smallmatrix}\bigr)$ in the Hermitian representation. This new matrix still has determinant one, its preserved squared Lorentz length (DS-G97y).

<!-- CLAIMS: C-045 -->
**Curvature** measures the leading effect of parallel transport around an infinitesimal loop. For a smooth connection let

<!-- CLAIMS: C-046 -->
$$
 F_{\mu\nu}=\partial_\mu A_\nu-\partial_\nu A_\mu+[A_\mu,A_\nu],\qquad
 [A_\mu,A_\nu]=A_\mu A_\nu-A_\nu A_\mu.
$$

<!-- CLAIMS: C-047 -->
Writing the coordinate covariant derivative as $D_\mu=\partial_\mu+A_\mu$, the commutator $[D_\mu,D_\nu]$ acts by multiplication by $F_{\mu\nu}$. Expanding the solution of the transport equation and inverting the forward map gives the backward edge matrix $U_{x\mu}=I_2+hA_\mu(x)+\frac{h^2}{2}(\partial_\mu A_\mu(x)+A_\mu(x)^2)+O(h^3)$, with a fixed direction $\mu$ and no sum. For smooth backward edge transports on a coordinate square, the product in the chosen convention is $P_{x,\mu\nu}=I_2+h^2F_{\mu\nu}(x)+O(h^3)$. The error notation means that the remaining matrix entries are bounded in magnitude by a constant times $h^3$ for small $h$. Terms of order $h$ cancel. The change of the connection across the square supplies the two derivatives, while multiplication of the order-$h$ matrices supplies the commutator. The discrete gravitational action uses the plaquette's Lorentz image for curvature and the coframes for converting the indices and weighting the volume. Let $U$ denote the whole array of lattice links (DS-G97s, DS-G97y).

## The coupled measure and the coframe marginal

<!-- CLAIMS: C-048 -->
A **configuration** is a choice of all values of $(E,U)$. A **measure** assigns weights to sets of configurations and is countably additive, meaning the weight of a countable disjoint union is the sum of the weights. A **probability measure** has nonnegative weights and total weight one. An **observable** is a function of a configuration, and its expectation is the integral of that function against the measure. A **coupled measure** here is the joint measure on the complete configurations $(E,U)$. For a probability law the two arrays are independent when the joint measure factors into their separate laws. A rule for weighting configurations that depends on both arrays can generate correlations even when the starting probability is a product (DS-G97s, DS-G97w).

## Marginalization by summing or integrating

<!-- CLAIMS: C-049 -->
Suppose there are finitely many coframe and link values, with joint probability $p(E,U)$. If we observe only the coframe, we add the probabilities of every link value that could have accompanied it. Thus $p_E(E)=\sum_U p(E,U)$. An observable $O(E)$ that uses only the coframe obeys

<!-- CLAIMS: C-050 -->
$$
 \sum_{E,U}O(E)p(E,U)=\sum_E O(E)p_E(E).
$$

<!-- CLAIMS: C-051 -->
Here the subscript $E$ indicates the variable retained. When the matrices vary continuously, sums are replaced by integrals against the chosen measure. The measure on the retained variable is called the **marginal**. Formally, for any allowed set $\mathcal A$ of coframes, the coframe marginal is $\mu_E(\mathcal A)=\mu(\{(E,U):E\in\mathcal A\})$. This definition also works for complex weights. The same coframe marginal can arise from different joint measures, so mixed observables involving $U$ need the joint measure itself (DS-G97w).

## Continuous example with positive weights

<!-- CLAIMS: C-052 -->
Let $X$ and $Y$ be real numbers that serve as simplified stand-ins for one geometry variable and one connection variable. Start from independent weights proportional to $\exp[-(2x^2+y^2)/2]$. Here $x$ and $y$ are possible values of $X$ and $Y$. A density gives the probability of a region by integration over that region. Multiply the reference weight by $e^{-xy}$ and divide by its new total mass. The joint density becomes

<!-- CLAIMS: C-053 -->
$$
 p(x,y)=\frac{1}{2\pi}\exp\left[-\frac{2x^2+2xy+y^2}{2}\right]
       =\frac{1}{2\pi}\exp\left[-\frac{x^2+(y+x)^2}{2}\right].
$$

<!-- CLAIMS: C-054 -->
Completing the square in $y$ separates the part that varies with geometry from the conditional connection distribution. The latter is a unit-variance Gaussian centered at $-x$. At each $x$, integrating the unnormalized factor $\exp[-(y+x)^2/2]$ over $y$ supplies the same factor $\sqrt{2\pi}$. The geometry marginal is a centered Gaussian with variance one. Its density and the general centered Gaussian density of variance $\sigma^2$ are given below (DS-G97x).

<!-- CLAIMS: C-055 -->
$$
 p_X(x)=\frac{\exp(-x^2/2)}{\sqrt{2\pi}},\qquad p_\sigma(x)=\frac{\exp[-x^2/(2\sigma^2)]}{\sqrt{2\pi\sigma^2}}.
$$

<!-- CLAIMS: C-056 -->
For a centered Gaussian with $\sigma^2>0$, the mean is zero and the variance $\sigma^2$ is the expectation of $X^2$. The reference geometry density was $\exp(-x^2)/\sqrt\pi$, with variance $1/2$. The coupling broadens the geometry distribution. The covariance of $X$ and $Y$, defined by $\mathbb E[XY]-\mathbb E[X]\mathbb E[Y]$, is $-1$. This mixed correlation is an additional property of the joint law (DS-G97x).

<!-- CLAIMS: C-057 -->
![A tilted joint Gaussian and the wider geometry marginal obtained by integrating over the vertical coordinate.](sl2_measure_tutorial_gaussian.pdf)

## Oscillatory example with complex weights

<!-- CLAIMS: C-058 -->
An action is a real function of the whole field configuration in the examples here. In a Euclidean calculation one can use the positive factor $\exp(-S_{\rm E})$ for a real Euclidean action $S_{\rm E}$. The Lorentzian calculation uses a metric with one timelike and three spacelike directions and weights configurations by the phase $\exp(iS)$ of a real action $S$, where $i^2=-1$. A phase has absolute value one. Phases can reinforce or cancel when added. For example, the two equal half-weights $\tfrac12 e^{i\pi/3}$ and $\tfrac12 e^{-i\pi/3}$ have real parts $1/4$ and opposite imaginary parts. Their sum is the real number $1/2$. The arrows in the figure show the addition in the complex plane (DS-G97w, DS-G97x).

<!-- CLAIMS: C-059 -->
![At one coframe value the two link contributions have opposite imaginary parts, reducing the total conditional weight.](sl2_measure_tutorial_phase.pdf)

<!-- CLAIMS: C-060 -->
Take two coframes with unit time scale and spatial scales $1$ and $2$. Their spatial metric components $g_{11}$ are $-1$ and $-4$. Give the coframes equal reference probability and allow two equally likely link values at either coframe. At spatial scale $1$ use zero action for both links, so their conditional phase average is $1$. At scale $2$ use opposite actions $\pm\pi/3$, so their conditional phase average is $1/2$. Multiplying by the original coframe probabilities gives unnormalized weights $1/2$ and $1/4$. Dividing by their sum $3/4$ gives the marginal weights $2/3$ and $1/3$. The average of $g_{11}$ changes from $-5/2$ under the reference law to $-2$ under the marginal. Real-time marginals can have complex weights. This example has real marginal weights because its phases come in conjugate pairs (DS-G97w, DS-G97x).

<!-- CLAIMS: C-061 -->
![Summing over link choices in each row produces the unnormalized coframe marginal.](sl2_measure_tutorial_weight_table.pdf)

<!-- CLAIMS: C-062 -->
Read across the table before reading down. Across a row, the coframe is fixed and the links are being summed. Down the last column, the coframe changes and the link label is gone. If you want a statistic of the geometry, use this last column after dividing by its total. If you want to know whether a particular link value accompanies the second coframe, go back to the four entries of the joint measure (DS-G97w, DS-G98a).

## Reading the SL2 formulas

<!-- CLAIMS: C-063 -->
At fixed nonzero lattice spacing, write $\mathbb P$ for the positive reference law on $(E,U)$ and $\mathbb P_E$ for its coframe marginal. The probability of the links at a specified coframe array is $\mathbb P(dU\mid E)$. Let $F(E)$ be their conditional phase average, $F(E)=\int e^{iS(E,U)}\mathbb P(dU\mid E)$. Let $Z=\int F(E)\mathbb P_E(dE)$ be the sum or integral over the remaining coframes. When $Z\ne0$, the joint and marginal weights are

<!-- CLAIMS: C-064 -->
$$
 d\mu(E,U)=\frac{e^{iS(E,U)}}{Z}\,\mathbb P(dE,dU),\qquad
 d\mu_E(E)=\frac{F(E)}{Z}\,\mathbb P_E(dE).
$$

<!-- CLAIMS: C-065 -->
The coframe marginal is the place to inspect how the links reweight the geometry. The coupled measure is needed to inspect geometry–curvature correlations. Normalization requires the complex number $Z$, so cancellations matter for the existence and stability of both measures (DS-G97s, DS-G97w).

<!-- CLAIMS: C-066 -->
A refinement is a sequence with $h\to0$. Damping is the additional positive factor used to render the reference link integral finite. In this SL2 calculation it contains $e^{-\epsilon_h\cosh r}$ with $\epsilon_h>0$ and boost rapidity $r$, the parameter for a Lorentz boost mixing time and a spatial direction through $\cosh r$ and $\sinh r$. For $\epsilon_h\to0$, consider the SL2 refinement with bare coupling $\kappa_h=\bar\kappa\epsilon_h^{-4}$ and fixed $\bar\kappa>0$. In this refinement, the coframe marginal tends to the prescribed coframe law on each lattice, uniformly in observables bounded by one in absolute value. In the same refinement, the total variation of the marginal of an unscaled plaquette holonomy tends to zero on every compact set. The total variation of a complex measure on a set is the supremum of sums of absolute weights over partitions of that set. It measures size without cancellations. A compact set of holonomies is a closed bounded subset in the matrix coordinates. Thus one can control the geometry marginal while the link degrees of freedom still fail the compact-set control needed for a joint continuum with unscaled holonomies. At fixed bare coupling in the same damping prescription, $Z$ tends to zero and the normalized joint total variation is unbounded along the refinements where it is defined (DS-G97s, DS-G97t, DS-G97u).

## A short lesson you can give from this guide

<!-- CLAIMS: C-067 -->
**Draw the objects first.** Draw the circle and two attached tangent lines. Have someone put an arrow on each line and say aloud what must be specified before those arrows can be compared. Then draw a base point and two differently labeled fibers above it, one for tangent vectors and one for spinors. Both live over one point; the rule for how each set of components transforms tells you which object you are carrying (DS-G97b, DS-G97y, DS-G98a).

<!-- CLAIMS: C-068 -->
**Move one arrow around the square.** Start at the lower left corner of the plaquette figure. Ask a reader to point to the first arrow and locate its factor in the product. It is the rightmost factor because matrix products act from right to left. After completing the circuit, the output and input live in the same fiber, so you can now compare them directly. This is the step that makes a loop useful as a curvature probe (DS-G97s, DS-G97y).

<!-- CLAIMS: C-069 -->
**Hide the link column.** Give a reader the four complex entries in the weight-table figure. Ask for the normalized weight assigned to the second coframe in this example. Sum its two entries to get $1/4$, then divide by $3/4$ to obtain $1/3$. Now ask for the joint weight of the second coframe together with the $+$ link. Return to the upper half-phase in the second row and divide its weight by $3/4$ to get $e^{i\pi/3}/3$. The marginal has already summed that entry with the $-$ entry. The difference between these two questions is the difference between a coframe marginal and a coupled measure (DS-G97w, DS-G98a).
