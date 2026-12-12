# How to compare fields at different points

<!-- CLAIMS: C-001 -->
A student can write the numbers $(0,1)$ twice and still be describing two different things. The first question to ask is **where does each object live?** This lesson follows the objects in order of dependence. A base point determines a fiber. A frame assigns components within it. A connection compares fibers along paths. Lattice links assemble into loop maps. Finally, a measure weights configurations of all those objects, and a marginal records the weight of the coframe alone.


## Points, fibers, and bundles

### Start with a circle and two arrows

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
A **tangent vector** describes a possible velocity at one point. A **fiber** is the complete collection of objects lying over a specified point (DS-G98a, DS-G98k).

<!-- CLAIMS: C-008 -->
**Definition.** A smooth $n$-manifold $M$ is a Hausdorff, second-countable topological space with a smooth atlas. Hausdorff means distinct points have disjoint open neighborhoods, and second-countable means a countable family of open sets generates all open sets by unions. An atlas is a cover of $M$ by open sets $U_i$, each with a chart $\chi_i:U_i\to V_i$ that is a continuous bijection with continuous inverse onto an open $V_i\subset\mathbb R^n$. On every overlap the map $\chi_j\circ\chi_i^{-1}$ between the two coordinate images of $U_i\cap U_j$ is smooth in both directions. Smooth means differentiable of every order with continuous derivatives. Two smooth curves through $p$ at parameter zero are equivalent if $(\chi\circ c)'(0)$ agrees for both. The chain rule makes this independent of the chart. The equivalence classes form the real vector space $T_pM$, with addition and scalar multiplication given by the coordinate velocities. For a smooth map $f:M\to M'$ the differential $df_p:T_pM\to T_{f(p)}M'$ maps the class of $c$ to that of $f\circ c$ (DS-G98a, DS-G98k).

<!-- CLAIMS: C-009 -->
**Definition.** For a map $\pi:\mathcal E\to M$, its fiber at $p$ is the set $\mathcal E_p=\pi^{-1}(\{p\})$. A general fiber is a set and the type of map determines its additional structure. For tangent vectors take $\mathcal E=TM=\coprod_{p\in M}T_pM$, the disjoint union with projection $(p,v)\mapsto p$. Its fiber at $p$ is $\{p\}\times T_pM$, canonically identified with $T_pM$. For the unit circle $S^1$, it is the line of velocities perpendicular to $p$. The elements $(p,(0,1))$ and $(q,(-1,0))$ carry their two distinct base labels (DS-G98a, DS-G98k).


<!-- CLAIMS: C-010 -->
Now look at the right half of the figure. Choose increasing angle as the positive direction everywhere on the displayed arc. A velocity is then one number $a$ times $c'(\theta)$. The full record is $(\theta,a)$. The horizontal axis labels points of the circle. Each vertical line represents all the real speeds at that point. Moving **along** a vertical line changes a velocity at the same point. Moving horizontally while keeping $a$ fixed compares velocities at different points by keeping the same signed speed in the chosen tangent bases. The two drawings show the same family of tangent spaces in different ways. In the right-hand drawing the fiber lines represent possible velocities, including negative speeds. Their vertical direction on the paper has no geometric meaning in the original plane (DS-G98a).

<!-- CLAIMS: C-011 -->
A **vector bundle** gives a smoothly varying family of vector spaces over a base. A **section** chooses an object in each space and varies smoothly with the point (DS-G97y, DS-G98a, DS-G98k).

<!-- CLAIMS: C-012 -->
**Definition.** A smooth vector bundle of rank $k$ over $M$ is a smooth surjection $\pi:\mathcal E\to M$ with vector-space fibers, and for every $p$ an open neighborhood $U$ and a diffeomorphism $\tau:\pi^{-1}(U)\to U\times\mathbb K^k$. Here $\mathbb K$ is $\mathbb R$ or $\mathbb C$, a diffeomorphism is a smooth bijection with smooth inverse, and $\tau$ preserves the base projection and restricts to a linear isomorphism on each fiber. For $TM$ the chart map sends $(p,v)$ to $(p,d\chi_p v)$, where $d\chi_p$ is its derivative on tangent vectors. A smooth section is a smooth map $s:M\to\mathcal E$ such that $\pi\circ s=\mathrm{id}_M$. A tangent vector field is a smooth section of $TM$ (DS-G97y, DS-G98a, DS-G98k).


<!-- CLAIMS: C-013 -->
**Teach it back.** Ask a reader to draw the two tangent lines and place the same upward arrow at each point. Which of the two arrows is an allowed tangent velocity? Then ask the reader to draw two *copies of the number line* labeled $p$ and $q$. A good explanation separates the label of a fiber from the coordinates used for an element inside it (DS-G98a).

### Worked example with a two-dimensional fiber

<!-- CLAIMS: C-014 -->
On the unit sphere the arrows that count as velocities lie in a plane attached to the point. At the north pole that plane has horizontal directions. At the rightmost point one of those horizontal directions has become normal to the sphere (DS-G98k).

<!-- CLAIMS: C-015 -->
**Definition.** For $n\ge1$, the unit sphere is $S^n=\{x\in\mathbb R^{n+1}:x\cdot x=1\}$, where the dot denotes the Euclidean inner product. Its tangent fiber is identified, through the inclusion into $\mathbb R^{n+1}$, with $T_pS^n=\{v\in\mathbb R^{n+1}:p\cdot v=0\}$. Differentiating the sphere equation proves necessity. For $p\cdot v=0$, the curve $(p+tv)/\lVert p+tv\rVert$ has derivative $v$ at zero, which proves sufficiency. Here $\lVert x\rVert=\sqrt{x\cdot x}$. Local charts can be obtained by solving $x\cdot x=1$ for a coordinate that is nonzero at the chosen point, using the appropriate sign of the square root. The nonzero linear form $v\mapsto p\cdot v$ imposes one independent equation, so $\dim T_pS^n=n$ (DS-G98k).

<!-- CLAIMS: C-016 -->
Take $p=(0,0,1)$ and $q=(1,0,0)$ in $S^2$. Use the first two standard ambient vectors as a basis at $p$, and the second and third at $q$. The same two coefficients $(2,-1)$ give $v=(2,-1,0)$ at $p$ and $w=(0,2,-1)$ at $q$. Both are tangent at their stated points. Carrying $v$ unchanged in the ambient coordinates gives $q\cdot v=2$. Projecting it orthogonally instead gives $(0,-1,0)$, also distinct from $w$ (DS-G98k).

<!-- CLAIMS: C-017 -->
**Definition.** Orthogonal projection onto $T_qS^2$ is the linear map $P_q:\mathbb R^3\to T_qS^2$ given by $P_q(v)=v-(q\cdot v)q$. Its restriction to $T_pS^2$ has kernel $\operatorname{span}(e_1)$ and image $\operatorname{span}(e_2)$, where $e_1,e_2$ are standard ambient vectors. The kernel is the set sent to zero and the image is the set of all outputs. Its rank, the dimension of its image, is one. The map obtained by copying coefficients in the two chosen bases is an isomorphism and gives $w$ in this example (DS-G98k).

<!-- CLAIMS: C-018 -->
![Two attached tangent planes on the sphere and two ways of comparing their vectors.](sl2_measure_tutorial_fiber_surface.pdf)

<!-- CLAIMS: C-019 -->
**Teach it back.** Ask a learner to identify the direction the projection sends to zero. Ask which comparison could be parallel transport for a suitable connection, and what invertibility already rules out (DS-G98k).

### Worked example with a three-dimensional fiber

<!-- CLAIMS: C-020 -->
A sphere can have three independent tangent directions. On the unit sphere in four ambient coordinates, each point supplies one constraint on four velocity components. To see how a change of coordinates affects the same velocity, use two charts at one common point (DS-G98k).

<!-- CLAIMS: C-021 -->
**Construction.** On $S^3$ use the chart $u=(x_1,x_2,x_3)$ on $x_4>0$ and the chart $z=(x_2,x_3,x_4)$ on $x_1>0$. Their images are the open unit ball in $\mathbb R^3$. In the first chart $x_4=\sqrt{1-u\cdot u}$, and in the second chart $x_1=\sqrt{1-z\cdot z}$. On the overlap $\lVert u\rVert<1$ and $u_1>0$, the chart transition is $z(u)=(u_2,u_3,\sqrt{1-u\cdot u})$. A tangent vector with $u$-components $v_u$ has $z$-components $D z(u)v_u$, by the chain rule (DS-G98k).

<!-- CLAIMS: C-022 -->
At $r=(1/\sqrt2,0,0,1/\sqrt2)$ the first chart gives $u=(1/\sqrt2,0,0)$. Choose $v_u=(2,-1,3)$. Differentiating the sphere equation at $r$ gives the fourth ambient component $-2$. The transition derivative there is $Dz(u(r))=\bigl(\begin{smallmatrix}0&1&0\\0&0&1\\-1&0&0\end{smallmatrix}\bigr)$. The ambient tangent vector is $(2,-1,3,-2)$ and the second chart reads it as $v_z=(-1,3,-2)$. In the diagram, $b_j$ is the image of the $j$th standard basis vector of $\mathbb R^3$ under the differential of the inverse of the $u$ chart at $u(r)$. In particular the two triples describe one vector in the same fiber $T_rS^3$ (DS-G98k).

<!-- CLAIMS: C-023 -->
![A three-dimensional tangent fiber described with two overlapping charts on the three-sphere.](sl2_measure_tutorial_fiber_hypersphere.pdf)

<!-- CLAIMS: C-024 -->
**Teach it back.** Give students the triple $v_z$ and ask them to reconstruct the first ambient component from $r\cdot v=0$. Have them explain how this change of coordinates in one fiber differs from the example on $S^2$, which compares two fibers (DS-G98k).


## Frames, coframes, and metrics

### A frame labels an arrow. A coframe reads its components.

<!-- CLAIMS: C-025 -->
A **frame** gives names to the directions used to describe an arrow. In a chart $x^\mu$ of four-dimensional spacetime, differentiating the coordinates of a curve gives the coordinate components of its tangent (DS-G97y, DS-G98a).

<!-- CLAIMS: C-026 -->
**Definition.** A frame at $p$ is an ordered basis $(e_0,\ldots,e_3)$ of $T_pM$. A local frame is a tuple of smooth vector fields forming such a basis at every point of an open set. The coordinate frame consists of the vectors $\partial/\partial x^\mu$ sent to the standard basis columns by the chart differential. Equivalently a frame specifies an isomorphism $\mathbb R^4\to T_pM$ that maps each standard basis vector to $e_a$ (DS-G97y, DS-G98a).


<!-- CLAIMS: C-027 -->
A **covector** reads one number from an arrow. A **coframe** reads its entire list of frame components (DS-G97y, DS-G98a).

<!-- CLAIMS: C-028 -->
**Definition.** The cotangent space is $T_p^*M=\operatorname{Hom}_{\mathbb R}(T_pM,\mathbb R)$, the space of real linear maps to $\mathbb R$. Its smooth dual bundle $T^*M$ has these fibers, with covector component columns transforming by $G^{-\mathsf T}$ when vector columns transform by $G$ in overlapping frames. This rule preserves the pairing. A smooth section of $T^*M$ is a one-form. The coframe $(e^0,\ldots,e^3)$ dual to $(e_0,\ldots,e_3)$ is the unique ordered basis satisfying $e^a(e_b)=\delta^a_b$, where $\delta^a_b$ is one for $a=b$ and zero otherwise. In the coordinate frame the dual basis is $dx^\mu$, and a tangent vector $V$ has coordinate components $V^\mu=dx^\mu(V)$ (DS-G97y, DS-G98a).


<!-- CLAIMS: C-029 -->
$$
 e^a=\sum_\mu e^a{}_\mu\,dx^\mu,\qquad V^a=e^a(V)=\sum_\mu e^a{}_\mu V^\mu .
$$

<!-- CLAIMS: C-030 -->
The numbers $V^\mu$ are coordinate components; $V^a$ are frame components. The matrix $e^a{}_\mu$ takes the first list of numbers to the second (DS-G97s, DS-G97y, DS-G98a).

### Work a coframe out by hand

<!-- CLAIMS: C-031 -->
Use two plane coordinates $x,y$ and choose the covectors $e^1=2\,dx$ and $e^2=dy$. To find the dual frame, ask for a first vector on which $e^1$ returns one and $e^2$ returns zero. Its coordinate components must be $(1/2,0)$. The second vector is $(0,1)$. For the displacement with coordinate components $(1,1)$, the coframe returns $(2,1)$. You can reconstruct the original arrow as two copies of the first basis vector, each a half-unit in the $x$-coordinate, and one copy of the second. The figure lets students count these steps (DS-G98a).

<!-- CLAIMS: C-032 -->
![Reading a displacement in coordinate units and in the units set by a coframe.](sl2_measure_tutorial_coframe_units.pdf)

<!-- CLAIMS: C-033 -->
A **metric** gives a scalar pairing of two tangent vectors at the same point (DS-G97y, DS-G98a).

<!-- CLAIMS: C-034 -->
**Definition.** A smooth pseudo-Riemannian metric is a smooth section $g$ of $\operatorname{Sym}^2(T^*M)$, the bundle whose elements are symmetric real bilinear forms, such that the map $v\mapsto g_p(v,\cdot)$ from $T_pM$ to $T_p^*M$ is an isomorphism at each $p$. The signature counts positive and negative directions in a diagonal basis. A Riemannian metric is positive definite. With our convention a Lorentzian metric has signature $(1,3)$, with one positive direction and three negative directions. An orientation is a continuous choice of a class of ordered bases, with two bases equivalent when their change-of-basis determinant is positive. A time orientation is a continuous choice of the future component of the set of timelike vectors, those with positive squared Lorentz length (DS-G97y).

<!-- CLAIMS: C-035 -->
Declare the frame of the plane example orthonormal, so its metric matrix in that frame is $I_2$. In coordinate components it becomes $\operatorname{diag}(4,1)$ and the displacement has squared length five. In the spacetime example the frame form is $\eta=\operatorname{diag}(1,-1,-1,-1)$. The coframe transports this bilinear form back to the coordinate tangent space (DS-G97y, DS-G98a).


<!-- CLAIMS: C-036 -->
$$
 g_{\mu\nu}=\sum_{a,b}\eta_{ab}e^a{}_\mu e^b{}_\nu,\qquad
 dV=\det(e)\,d^4x .
$$

<!-- CLAIMS: C-037 -->
The volume tells us what the coframe counts as a unit cell. **Definition.** The metric volume density in a chart is $\sqrt{|\det(g_{\mu\nu})|}\,|dx^0\cdots dx^3|$. On a positively oriented chart with a positively oriented invertible coframe this is the volume element in the equation above because $|\det\eta|=1$. On the lattice let $E$ be the array of site coframes, one for each site (DS-G97s, DS-G97y, DS-G98a).


<!-- CLAIMS: C-038 -->
**Teach it back.** Keep the coframe $e^1=2\,dx,\ e^2=dy$ and ask for the frame components of the coordinate displacement $(1/2,-2)$. They are $(1,-2)$. Have the reader reconstruct the displacement from the two frame vectors. The reconstruction tests whether the reader knows what acts on a vector and what is a vector (DS-G98a).

## Connections and transport between fibers

<!-- CLAIMS: C-039 -->
A **path** tells you where to make the comparison. A **connection** supplies the rule for transporting a vector along that route (DS-G97y).

<!-- CLAIMS: C-040 -->
**Definition.** A path in $M$ here is a piecewise smooth map $\gamma:[a,b]\to M$. For a vector bundle $\mathcal E$, a connection is a linear map $\nabla:\Gamma(\mathcal E)\to\Gamma(T^*M\otimes\mathcal E)$ satisfying $\nabla(fs)=df\otimes s+f\nabla s$. Here $\Gamma$ denotes smooth sections, $f$ is a smooth scalar function, and the target consists of smooth assignments of a linear map $T_pM\to\mathcal E_p$ at each point. In a local frame this operator acts on component columns as $dv+\sum_\mu A_\mu v\,dx^\mu$, with matrix coefficients $A_\mu$ (DS-G97y).

<!-- CLAIMS: C-041 -->
**Definition.** Parallel transport along $\gamma$ is the endpoint map $P_\gamma:\mathcal E_{\gamma(a)}\to\mathcal E_{\gamma(b)}$ obtained by solving the covariant differential equation below with each initial value. Solve on subintervals lying within frame charts and compose the solutions using the frame transitions. The resulting map is linear and invertible, and reversing the path gives the inverse. In the circle example the usual intrinsic metric connection keeps the signed speed in the oriented unit tangent basis fixed. In general the map can depend on the route (DS-G97y).


<!-- CLAIMS: C-042 -->
For components $v(t)$ of a vector along the path, set $A_t=\sum_\mu\dot\gamma^\mu(t)A_\mu(\gamma(t))$, with $\dot\gamma^\mu=d\gamma^\mu/dt$. The **covariant derivative along the path** is $D_tv=dv/dt+A_tv$. The components are parallel transported if

<!-- CLAIMS: C-043 -->
$$
 D_tv=0,\qquad \frac{dv}{dt}=-A_t v.
$$

<!-- CLAIMS: C-044 -->
The ordinary derivative tells you how the component numbers change. The connection term corrects for how the local basis is being compared along the path. The condition asks that the two changes cancel. The solution of this linear differential equation for each initial value defines a linear map $P_\gamma$ between the endpoint fibers. If $\gamma_2$ follows $\gamma_1$, the map for the piecewise path is $P_{\gamma_2}P_{\gamma_1}$. Thus the rightmost matrix acts first (DS-G97y).

<!-- CLAIMS: C-045 -->
Consider an ordinary flat plane with its usual flat connection. In a fixed Cartesian basis the parallel transport of $(1,0)$ keeps those components constant along the path. Now choose a basis whose two columns are $(\cos\theta,\sin\theta)$ and $(-\sin\theta,\cos\theta)$, with a varying angle $\theta$. Call this change-of-basis matrix $B(\theta)$. The same vector has components $B^{-1}(1,0)^{\mathsf T}=(\cos\theta,-\sin\theta)^{\mathsf T}$ in the moving basis, where the superscript $\mathsf T$ denotes transpose. These components are $(0,-1)$ at a quarter-turn. With $\theta$ as the path parameter the connection matrix in the moving basis is $B^{-1}dB/d\theta$. It cancels the ordinary derivative of the moving components in the parallel-transport equation (DS-G97y).

<!-- CLAIMS: C-046 -->
![The same parallel vector with two different sets of basis components in a flat plane.](sl2_measure_tutorial_frames.pdf)

<!-- CLAIMS: C-047 -->
A **frame change** relabels the components of every vector at once. **Definition.** Locally it is a smooth map $G:U\to\mathrm{GL}(k,\mathbb K)$, the group of invertible $k\times k$ matrices, taking component columns to $v'=Gv$. This is the convention in the following formulas. It describes the same geometric connection in the new component system (DS-G97y).


<!-- CLAIMS: C-048 -->
$$
 \begin{aligned}
 A'_\mu&=G A_\mu G^{-1}-(\partial_\mu G)G^{-1},\\
 D'_t v'&=G D_t v,\qquad P'_\gamma=G(y)P_\gamma G(x)^{-1}.
 \end{aligned}
$$

<!-- CLAIMS: C-049 -->
Here $\partial_\mu$ is a coordinate derivative, and $x$ and $y$ are the initial and final points. The equation for parallel transport is independent of the choice of frames (DS-G97y).

### Predict before calculating

<!-- CLAIMS: C-050 -->
In the rotating-frame figure the blue arrow has the same direction in the flat plane in both panels. If the frame turns counterclockwise through a quarter-turn, predict the sign of the component along its second basis vector before evaluating the matrix. It is negative because the second basis vector then points left. This is how to diagnose a sign error in the parallel-transport equation (DS-G97y).

## Spinors and their transformation rules

<!-- CLAIMS: C-051 -->
A **representation** tells a group how to act on a vector space (DS-G97b, DS-G97y).

<!-- CLAIMS: C-052 -->
**Definition.** A representation of a Lie group $G$ on $V$ is a smooth homomorphism $\rho:G\to\mathrm{GL}(V)$. A Lie group is a smooth manifold with smooth multiplication and inversion; a homomorphism preserves multiplication. Here $\mathrm{SL}(2,\mathbb C)=\{S\in\operatorname{Mat}_{2\times2}(\mathbb C):\det S=1\}$. Its left Weyl representation is $\rho_L(S)=S$ on $\mathbb C^2$. The right Weyl representation is $\rho_R(S)=(S^\dagger)^{-1}$, where $\dagger$ is conjugate transpose. The Dirac representation is their direct sum on $\mathbb C^2\oplus\mathbb C^2$ (DS-G97b, DS-G97y).

<!-- CLAIMS: C-053 -->
To express a four-vector in the same matrix language, define the Pauli matrices $\sigma_1=\bigl(\begin{smallmatrix}0&1\\1&0\end{smallmatrix}\bigr)$, $\sigma_2=\bigl(\begin{smallmatrix}0&-i\\i&0\end{smallmatrix}\bigr)$, and $\sigma_3=\bigl(\begin{smallmatrix}1&0\\0&-1\end{smallmatrix}\bigr)$, with $i^2=-1$. The vector with real frame components $v^a$ is represented by the Hermitian matrix $H(v)=v^0 I_2+\sum_{j=1}^3 v^j\sigma_j$. A Hermitian matrix equals its conjugate transpose, and $I_2$ is the two-dimensional identity. The matrix determinant is $(v^0)^2-\sum_{j=1}^3(v^j)^2$. Under the spin frame change $G_{\rm s}$, the vector transforms by

<!-- CLAIMS: C-054 -->
$$
 H(v)\longmapsto G_{\rm s} H(v) G_{\rm s}^\dagger .
$$

<!-- CLAIMS: C-055 -->
This is a linear map on the four real vector components and preserves the determinant. Denote its Lorentz matrix by $L(G_{\rm s})$ (DS-G97b, DS-G97y). It preserves the metric form $\eta$ and satisfies $L(G_1G_2)=L(G_1)L(G_2)$. The kernel is the set of spin matrices whose induced vector action is the identity. It consists of $I_2$ and $-I_2$. Indeed, if the map fixes every Hermitian $H$, its action on $I_2$ forces $G_{\rm s}G_{\rm s}^\dagger=I_2$, and its action on the Pauli matrices forces $G_{\rm s}$ to be scalar. The determinant-one condition then gives exactly the two signs (DS-G97b, DS-G97y).

### The Lorentz group and its double cover

<!-- CLAIMS: C-056 -->
**Definition.** The proper orthochronous Lorentz group is the group of real $4\times4$ matrices $L$ with $L^{\mathsf T}\eta L=\eta$, $\det L=1$ and $L^{0}{}_{0}>0$. Here the last condition preserves the chosen future component of the timelike cone. The Hermitian-matrix action gives the standard double cover onto this group with kernel $\{\pm I_2\}$. For surjectivity, a boost can carry the initial future unit time vector to the image of that vector under any proper orthochronous transformation. The remaining map fixes the time vector and is a proper spatial rotation. A boost of rapidity $r$ in unit spatial direction $\widehat n$ lifts to $\exp[(r/2)\sum_j \widehat n_j\sigma_j]$ in the Hermitian representation, and rotations lift through the unitary subgroup, by the half-angle formula below with its axis chosen to be $\widehat n$. A double cover has two local inverse sheets over each sufficiently small open neighborhood (DS-G97b, DS-G97y).


### Spin structures and spinor fibers

<!-- CLAIMS: C-057 -->
A **spinor** lives in its own fiber over a spacetime point. A spin frame tells you how to name its components (DS-G97b, DS-G97y).

<!-- CLAIMS: C-058 -->
**Definition.** Assume an oriented and time-oriented Lorentzian four-manifold $M$ with a spin structure. A principal $G$-bundle is locally a product $U\times G$ with trivializations preserving the projection and intertwining the right action with right multiplication in $G$. It carries a smooth right action of $G$ that is free and transitive on each fiber: any two points in that fiber are related by a unique group element. Here a spin structure is a principal $\mathrm{SL}(2,\mathbb C)$-bundle $Q$ and a smooth map to the bundle of oriented, future-oriented orthonormal Lorentz frames over $\mathrm{id}_M$, equivariant for $L$. Thus $qS$ maps to the frame of $q$ acted on by $L(S)$, and the map is two-to-one on each fiber. A spinor bundle for $\rho$ is the quotient of $Q\times V$ by $(qS,\xi)\sim(q,\rho(S)\xi)$, projected to the base point of $q$. A spinor at $p$ is an element of the corresponding quotient fiber. A spinor field is a smooth section (DS-G97b, DS-G97y).

<!-- CLAIMS: C-059 -->
A geometric change of spin frame $q'=qS$ changes the coordinates of the same spinor by $\xi'=\rho(S)^{-1}\xi$. We write $G_{\rm s}$ for the **component** change in the left Weyl representation, so $G_{\rm s}=S^{-1}$ for that geometric change. The corresponding component change on Hermitian vector matrices is $H\mapsto G_{\rm s}HG_{\rm s}^\dagger$. The sign convention is the same in the link transformation below (DS-G97b, DS-G97y).

<!-- CLAIMS: C-060 -->
For example, $G_{\rm s}(\theta)=\operatorname{diag}(e^{-i\theta/2},e^{i\theta/2})$ gives the spatial rotation through angle $\theta$ in the $1$–$2$ plane. Acting on $H=\sigma_1$ gives $\cos\theta\,\sigma_1+\sin\theta\,\sigma_2$. At $\theta=2\pi$ the vector rotation is the identity and the spin rotation is $-I_2$. At $\theta=4\pi$ the spin rotation is $I_2$. These statements concern a continuously lifted rotation of frames. Try teaching the half-angle result by following the phase of the first spinor component. At a full physical turn that phase has traveled only halfway around its circle, while the ordinary vector has completed a full turn (DS-G97b, DS-G97y).

<!-- CLAIMS: C-061 -->
The **spin connection** is the comparison rule for spin frames. **Definition.** It is a principal connection on $Q$, given by a smooth right-equivariant distribution of tangent subspaces complementary to the tangent spaces of the fibers. In a local spin frame its connection one-form takes values in $\mathfrak{sl}(2,\mathbb C)=\{A\in\operatorname{Mat}_{2\times2}(\mathbb C):\operatorname{tr}A=0\}$, the tangent Lie algebra at the group identity. It induces the vector-bundle connection $d+A$ in the left Weyl representation. Along a path, the induced comparison of vectors in the Hermitian representation is (DS-G97b, DS-G97y).


<!-- CLAIMS: C-062 -->
$$
 D_t H=\frac{dH}{dt}+A_tH+H A_t^\dagger.
$$

<!-- CLAIMS: C-063 -->
Indeed, if $P$ solves $dP/dt=-A_tP$ with $P=I_2$ initially, differentiating $P H_{\rm initial} P^\dagger$ gives the vector equation $D_tH=0$. The spinor transport is multiplication by $P$, and the vector transport is the induced action by $L(P)$. Tracelessness of $A_t$ keeps $\det P=1$ because $(d/dt)\det P=-\operatorname{tr}(A_t)\det P$, where $\operatorname{tr}$ is the sum of diagonal entries (DS-G97b, DS-G97y).

## Lattice links, loops, and curvature

<!-- CLAIMS: C-064 -->
A **lattice link** is the comparison map placed on an edge of the grid. **Definition.** At spacing $h>0$ use a finite coordinate grid of sites and a positively indexed edge specified by $(x,\mu)$ with other endpoint $y=x+h\hat\mu$, where $\hat\mu$ is the coordinate unit vector. In the convention of this lesson, $U_{x\mu}\in\mathrm{SL}(2,\mathbb C)$ represents the linear isomorphism from the left Weyl fiber at $y$ to the fiber at $x$. The opposite orientation has inverse map. A continuum connection produces such maps by parallel transport, while the lattice model integrates independent edge variables. To move a tangent vector from $y$ to $x$, read it with $e(y)$, apply $L(U_{x\mu})$, then reconstruct with $e(x)^{-1}$. In coordinate components the map is $e(x)^{-1}L(U_{x\mu})e(y)$ (DS-G97b, DS-G97s, DS-G97y).


<!-- CLAIMS: C-065 -->
A **plaquette** is one square of the grid. Its **holonomy** is the round-trip transport. **Definition.** The plaquette based at $x$ in distinct directions $\mu,\nu$ is the oriented boundary of the cell with corners $x$, $x+h\hat\mu$, $x+h\hat\mu+h\hat\nu$, $x+h\hat\nu$, in the traversal specified below. Holonomy at $x$ is composition of the edge maps around the resulting closed path, a linear automorphism of the fiber at $x$. In this convention its matrix is (DS-G97s, DS-G97y).


<!-- CLAIMS: C-066 -->
$$
 P_{x,\mu\nu}=U_{x\mu}\,U_{x+h\hat\mu,\nu}\,
 U_{x+h\hat\nu,\mu}^{-1}\,U_{x\nu}^{-1}.
$$

<!-- CLAIMS: C-067 -->
Read from right to left: first move along $+\hat\nu$, then $+\hat\mu$, then $-\hat\nu$, then $-\hat\mu$. Changing spin frames independently at the corners transforms an edge from $y$ to $x$ by $G(x)U_{x\mu}G(y)^{-1}$. The intermediate frame changes cancel in the product, leaving $P\mapsto G(x)P G(x)^{-1}$. Thus its trace is **gauge invariant**. Formally a function $f$ of links is invariant if $f(G\cdot U)=f(U)$ for all independent allowed frame changes $G$ at the sites, acting by the endpoint rule above (DS-G97s, DS-G97y).

<!-- CLAIMS: C-068 -->
![The plaquette path and the order of the four transport factors.](sl2_measure_tutorial_plaquette.pdf)

<!-- CLAIMS: C-069 -->
For an explicit example, take both backward $\mu$ links equal to $A=\bigl(\begin{smallmatrix}1&1\\0&1\end{smallmatrix}\bigr)$, and both backward $\nu$ links equal to $B=\bigl(\begin{smallmatrix}1&0\\1&1\end{smallmatrix}\bigr)$. The unit-determinant matrices $A$ and $B$ do not commute. Their plaquette product is $ABA^{-1}B^{-1}=\bigl(\begin{smallmatrix}3&-1\\1&0\end{smallmatrix}\bigr)$. The spinor $(1,0)^{\mathsf T}$ comes back as $(3,1)^{\mathsf T}$. The unit future vector, represented by $I_2$, comes back as $\bigl(\begin{smallmatrix}10&3\\3&1\end{smallmatrix}\bigr)$ in the Hermitian representation. This new matrix still has determinant one, its preserved squared Lorentz length (DS-G97y).

<!-- CLAIMS: C-070 -->
**Curvature** measures the leading change from a tiny round trip (DS-G97y).

<!-- CLAIMS: C-071 -->
**Definition.** For a connection $\nabla$ on $\mathcal E$ its curvature is the endomorphism-valued two-form $F(X,Y)=[\nabla_X,\nabla_Y]-\nabla_{[X,Y]}$, where the bracket of vector fields is their commutator acting on smooth functions. Here $\nabla_X s=(\nabla s)(X)$ for a section $s$, and an endomorphism is a linear map from a vector space to itself. At each point this two-form takes a pair of tangent vectors to an endomorphism of the fiber. In a coordinate frame, the coordinate vector fields commute and the curvature components are (DS-G97y).


<!-- CLAIMS: C-072 -->
$$
 F_{\mu\nu}=\partial_\mu A_\nu-\partial_\nu A_\mu+[A_\mu,A_\nu],\qquad
 [A_\mu,A_\nu]=A_\mu A_\nu-A_\nu A_\mu.
$$

<!-- CLAIMS: C-073 -->
Writing the coordinate covariant derivative as $D_\mu=\partial_\mu+A_\mu$, the commutator $[D_\mu,D_\nu]$ acts by multiplication by $F_{\mu\nu}$. Expanding the solution of the transport equation and inverting the forward map gives the backward edge matrix $U_{x\mu}=I_2+hA_\mu(x)+\frac{h^2}{2}(\partial_\mu A_\mu(x)+A_\mu(x)^2)+O(h^3)$, with a fixed direction $\mu$ and no sum. For smooth backward edge transports on a coordinate square, the product in the chosen convention is $P_{x,\mu\nu}=I_2+h^2F_{\mu\nu}(x)+O(h^3)$. The error notation means that the remaining matrix entries are bounded in magnitude by a constant times $h^3$ for small $h$. Terms of order $h$ cancel. The change of the connection across the square supplies the two derivatives, while multiplication of the order-$h$ matrices supplies the commutator. The discrete gravitational action uses the plaquette's Lorentz image for curvature and the coframes for converting the indices and weighting the volume. Let $U$ denote the whole array of lattice links (DS-G97s, DS-G97y).

## Measures on lattice configurations

### Joint measures and observables

<!-- CLAIMS: C-074 -->
A **configuration** is one complete choice of coframes and links. A **joint measure** gives weights to events about the full configuration. An **observable** assigns a number to a configuration (DS-G97s, DS-G97w).

<!-- CLAIMS: C-075 -->
**Definition.** For a finite lattice with site set $\mathcal V$ and a set $\mathcal L$ containing one chosen orientation for each edge, put $\mathcal X_E=\mathcal F^{\mathcal V}$ with $\mathcal F=\{e\in\mathbb R^{4\times4}:\det e>0,\ e_{\rm time}^{\mathsf T}\eta e_{\rm time}>0,\ (e_{\rm time})^0>0\}$, where $e_{\rm time}$ denotes the first column. Put $\mathcal X_U=\mathrm{SL}(2,\mathbb C)^{\mathcal L}$. They carry their Borel $\sigma$-algebras, generated by open sets in the matrix coordinates. A $\sigma$-algebra contains the whole space and is closed under complements and countable unions. Configurations are points of $\mathcal X=\mathcal X_E\times\mathcal X_U$ with the product $\sigma$-algebra. A positive measure is a countably additive map from measurable sets to $[0,\infty]$ taking the empty set to zero. Probability measures have mass one. A finite complex measure is countably additive with complex values and finite total variation. The size of a complex measure is its total variation. For a measurable set $A$, take the supremum over all finite measurable partitions $(A_j)$ of $A$:

<!-- CLAIMS: C-076 -->
$$
 |\mu|(A)=\sup_{(A_j)}\sum_j|\mu(A_j)|,\qquad
 \|\mu\|_{\mathrm{TV}}=|\mu|(\mathcal X).
$$

<!-- CLAIMS: C-077 -->
An observable is a measurable function on $\mathcal X$. Its expectation is its integral against the law. In the complex case we require that its absolute value be integrable against $|\mu|$. For a probability the coordinate arrays are independent if their joint law is the product of their marginal laws (DS-G97s, DS-G97w).


### Marginalization by summing or integrating

<!-- CLAIMS: C-078 -->
Suppose there are finitely many coframe and link values, with joint probability $p(E,U)$. If we observe only the coframe, we add the probabilities of every link value that could have accompanied it. Thus $p_E(E)=\sum_U p(E,U)$. An observable $O(E)$ that uses only the coframe obeys

<!-- CLAIMS: C-079 -->
$$
 \sum_{E,U}O(E)p(E,U)=\sum_E O(E)p_E(E).
$$

<!-- CLAIMS: C-080 -->
The **coframe marginal** keeps the coframe information and sums the weights over every compatible link value (DS-G97w).

<!-- CLAIMS: C-081 -->
**Definition.** Let $\pi_E(E,U)=E$. The coframe marginal is the pushforward $\mu_E=(\pi_E)_*\mu$, defined by $\mu_E(\mathcal A)=\mu(\pi_E^{-1}(\mathcal A))$ for every measurable $\mathcal A\subseteq\mathcal X_E$. This holds for both a probability and a finite complex joint measure. For integrable $O$ of the coframe alone, $\int O\,d\mu_E=\int(O\circ\pi_E)\,d\mu$. A mixed observable is a measurable $O(E,U)$ that depends on both arguments. Its expectation in general requires the joint law (DS-G97w).


### Continuous example with positive weights

<!-- CLAIMS: C-082 -->
Let $X$ and $Y$ be real numbers that serve as simplified stand-ins for one geometry variable and one connection variable. Start from independent weights proportional to $\exp[-(2x^2+y^2)/2]$. Here $x$ and $y$ are possible values of $X$ and $Y$. A density gives the probability of a region by integration over that region. Multiply the reference weight by $e^{-xy}$ and divide by its new total mass. The joint density becomes

<!-- CLAIMS: C-083 -->
**Definition.** A density $p$ of a probability law $\nu$ with respect to Lebesgue measure on $\mathbb R^d$ is a nonnegative measurable function satisfying $\nu(A)=\int_A p(x)\,d^dx$ for every Borel set $A$. In this example $d=2$. Multiplying the reference density by the positive factor $e^{-xy}$ gives an integrable product. Dividing by the integral of that product makes the density below integrate to one (DS-G97x).


<!-- CLAIMS: C-084 -->
$$
 p(x,y)=\frac{1}{2\pi}\exp\left[-\frac{2x^2+2xy+y^2}{2}\right]
       =\frac{1}{2\pi}\exp\left[-\frac{x^2+(y+x)^2}{2}\right].
$$

<!-- CLAIMS: C-085 -->
Completing the square in $y$ separates the part that varies with geometry from the conditional connection distribution. The latter is a unit-variance Gaussian centered at $-x$. At each $x$, integrating the unnormalized factor $\exp[-(y+x)^2/2]$ over $y$ supplies the same factor $\sqrt{2\pi}$. The geometry marginal is a centered Gaussian with variance one. Its density and the general centered Gaussian density of variance $\sigma^2$ are given below (DS-G97x).

<!-- CLAIMS: C-086 -->
**Definition.** In this joint-density example the conditional density at $X=x$ is $p_{Y\mid X}(y\mid x)=p(x,y)/p_X(x)$ for $p_X(x)>0$, where $p_X(x)=\int p(x,y)\,dy$. A real Gaussian with mean $a$ and variance $\sigma^2>0$ has density $(2\pi\sigma^2)^{-1/2}\exp[-(y-a)^2/(2\sigma^2)]$ (DS-G97x).


<!-- CLAIMS: C-087 -->
$$
 p_X(x)=\frac{\exp(-x^2/2)}{\sqrt{2\pi}},\qquad p_\sigma(x)=\frac{\exp[-x^2/(2\sigma^2)]}{\sqrt{2\pi\sigma^2}}.
$$

<!-- CLAIMS: C-088 -->
For a random variable $X$ with finite second moment the variance is $\operatorname{Var}(X)=\mathbb E[(X-\mathbb E X)^2]$. A centered Gaussian has $\mathbb E X=0$, so its variance is $\mathbb E[X^2]$. The reference geometry density was $\exp(-x^2)/\sqrt\pi$, with variance $1/2$. The coupling broadens the geometry distribution. The covariance of $X$ and $Y$, defined by $\mathbb E[XY]-\mathbb E[X]\mathbb E[Y]$, is $-1$. This mixed correlation is an additional property of the joint law (DS-G97x).

<!-- CLAIMS: C-089 -->
![A tilted joint Gaussian and the wider geometry marginal obtained by integrating over the vertical coordinate.](sl2_measure_tutorial_gaussian.pdf)

### Oscillatory example with complex weights

<!-- CLAIMS: C-090 -->
An action is a real function of the whole field configuration in the examples here. In a Euclidean calculation one can use the positive factor $\exp(-S_{\rm E})$ for a real Euclidean action $S_{\rm E}$. The Lorentzian calculation uses a metric with one timelike and three spacelike directions and weights configurations by the phase $\exp(iS)$ of a real action $S$, where $i^2=-1$. A phase has absolute value one. Phases can reinforce or cancel when added. For example, the two equal half-weights $\tfrac12 e^{i\pi/3}$ and $\tfrac12 e^{-i\pi/3}$ have real parts $1/4$ and opposite imaginary parts. Their sum is the real number $1/2$. The arrows in the figure show the addition in the complex plane (DS-G97w, DS-G97x).

<!-- CLAIMS: C-091 -->
**Definition.** The action here is a measurable real function $S:\mathcal X\to\mathbb R$ fixed by the choice of dynamics. Its Lorentzian phase is the function $\exp(iS):\mathcal X\to\{z\in\mathbb C:|z|=1\}$. For a positive reference measure $\mathbb P$, reweighting by a measurable integrable factor $w$ defines the complex measure $A\mapsto\int_Aw\,d\mathbb P$. Dividing by $\int w\,d\mathbb P$ gives mass one if that integral is nonzero. The Euclidean choice $w=e^{-S_{\rm E}}$ gives a probability if its integral is finite and positive (DS-G97w, DS-G97x).


<!-- CLAIMS: C-092 -->
![At one coframe value the two link contributions have opposite imaginary parts, reducing the total conditional weight.](sl2_measure_tutorial_phase.pdf)

<!-- CLAIMS: C-093 -->
Take two coframes with unit time scale and spatial scales $1$ and $2$. Their spatial metric components $g_{11}$ are $-1$ and $-4$. Give the coframes equal reference probability and allow two equally likely link values at either coframe. At spatial scale $1$ use zero action for both links, so their conditional phase average is $1$. At scale $2$ use opposite actions $\pm\pi/3$, so their conditional phase average is $1/2$. Multiplying by the original coframe probabilities gives unnormalized weights $1/2$ and $1/4$. Dividing by their sum $3/4$ gives the marginal weights $2/3$ and $1/3$. The average of $g_{11}$ changes from $-5/2$ under the reference law to $-2$ under the marginal. Real-time marginals can have complex weights. This example has real marginal weights because its phases come in conjugate pairs (DS-G97w, DS-G97x).

<!-- CLAIMS: C-094 -->
![Summing over link choices in each row produces the unnormalized coframe marginal.](sl2_measure_tutorial_weight_table.pdf)

<!-- CLAIMS: C-095 -->
Read across the table before reading down. Across a row, the coframe is fixed and the links are being summed. Down the last column, the coframe changes and the link label is gone. If you want a statistic of the geometry, use this last column after dividing by its total. If you want to know whether a particular link value accompanies the second coframe, go back to the four entries of the joint measure (DS-G97w, DS-G98a).

## The SL2 measure and its refinement

<!-- CLAIMS: C-096 -->
At a fixed lattice spacing, conditioning on $E$ asks what distribution the links have when that coframe array is specified (DS-G97s, DS-G97w).

<!-- CLAIMS: C-097 -->
**Definition.** A conditional link law is a probability kernel $K(E,\cdot)=\mathbb P(dU\mid E)$ on $\mathcal X_U$. For each Borel link set its value is a measurable function of $E$, and $\mathbb P(\mathcal A\times\mathcal B)=\int_{\mathcal A}K(E,\mathcal B)\mathbb P_E(dE)$ for all measurable rectangles. Here $\mathbb P$ is the positive reference probability and $\mathbb P_E=(\pi_E)_*\mathbb P$. Such a kernel exists here because the matrix domains are standard Borel spaces, meaning their measurable structures are Borel structures of separable complete metrizable spaces up to measurable isomorphism. Versions of $K$ agree for $\mathbb P_E$-almost every $E$. The conditional phase average is $F(E)=\int e^{iS(E,U)}K(E,dU)$ and the partition function is $Z=\int F(E)\mathbb P_E(dE)$. When $Z\ne0$, the joint and marginal laws are (DS-G97s, DS-G97w).


<!-- CLAIMS: C-098 -->
$$
 d\mu(E,U)=\frac{e^{iS(E,U)}}{Z}\,\mathbb P(dE,dU),\qquad
 d\mu_E(E)=\frac{F(E)}{Z}\,\mathbb P_E(dE).
$$

<!-- CLAIMS: C-099 -->
The coframe marginal is the place to inspect how the links reweight the geometry. The coupled measure is needed to inspect geometry–curvature correlations. Normalization requires the complex number $Z$, so cancellations matter for the existence and stability of both measures (DS-G97s, DS-G97w).

### Link damping and total variation

<!-- CLAIMS: C-100 -->
**Refinement** makes the grid spacing smaller. **Damping** suppresses the large noncompact link variables, and **total variation** measures the size of a complex measure before cancellations (DS-G97s, DS-G97t, DS-G97u).

<!-- CLAIMS: C-101 -->
**Definition.** Take a sequence of periodic lattices on a fixed box with spacings $h\downarrow0$. In time gauge the one-link probability used here is $C_{\epsilon}^{-1} e^{-\epsilon\cosh r}\,dH(U)$, where $dH$ is Haar measure, a nonzero positive regular Borel measure invariant under left translation, $\epsilon>0$, and $C_{\epsilon}$ is the integral of the numerator. The boost rapidity is the nonnegative number $r$ satisfying

<!-- CLAIMS: C-102 -->
$$
 [L(U)]^{0}{}_{0}=\cosh r .
$$

<!-- CLAIMS: C-103 -->
Here we use the fixed local time frames. With angular measures of mass one, the Haar radial density is proportional to $\sinh^2 r$ with respect to $dr$. The damping decays faster than every fixed exponential in $r$, so the one-link normalizer is finite. The reference link law in the scaling example is the product of these one-link laws. For a complex measure $\nu$, $|\nu|(A)=\sup\sum_j|\nu(A_j)|$ over finite measurable partitions of $A$, and $\|\nu\|_{\rm TV}=|\nu|(\mathcal X)$ (DS-G97s, DS-G97t, DS-G97u).

<!-- CLAIMS: C-104 -->
**Hypotheses of the example.** At each site the reference coframe is the block matrix $\bigl(\begin{smallmatrix}1+u_0&\boldsymbol\beta^{\mathsf T}\\0&I_3+C\end{smallmatrix}\bigr)$. The thirteen entries of $u_0$, $\boldsymbol\beta\in\mathbb R^3$ and $C\in\mathbb R^{3\times3}$ are independent uniforms on $[-1/10,1/10]$, also independent from site to site and from the links. Here a uniform distribution on an interval has constant density equal to the reciprocal of its length. Use the pure Einstein–Cartan curvature phase with matter and cosmological term set to zero. For each face let $F=e^{-1}$ at its root and $c_{\mu\nu,ab}=\det(e)(F^\mu{}_a F^\nu{}_b-F^\mu{}_b F^\nu{}_a)$. The action sums the contractions of these coefficients with $L(P)^0{}_i+L(P)^i{}_0$ for time–space frame pairs and $L(P)^i{}_j-L(P)^j{}_i$ for spatial frame pairs, counting each increasing frame pair once, with prefactor $h^2/(2\kappa_h)$. Here $\mu<\nu$ specifies the face and $i,j$ are spatial frame indices (DS-G97s, DS-G97t, DS-G97u).

<!-- CLAIMS: C-105 -->
Take $\epsilon_h\downarrow0$ and bare gravitational coupling $\kappa_h=\bar\kappa\epsilon_h^{-4}$ with $\bar\kappa>0$. The tested scaling gives $\|\mu_{E,h}-\mathbb P_{E,h}\|_{\rm TV}\to0$, where both measures in each comparison live on the same lattice. For the marginal $\nu_h$ of an unscaled plaquette holonomy it gives $|\nu_h|(K)\to0$ for each compact $K\subset\mathrm{SL}(2,\mathbb C)$. Compactness here is equivalent to being closed and bounded in the ambient matrix coordinates because the determinant-one group is closed there. At fixed bare coupling in the stated damping prescription, $Z_h\to0$ and the normalized joint total variation is unbounded along refinements for which $Z_h\ne0$. Indeed the normalized phase has modulus $1/|Z_h|$ everywhere and the reference measure has mass one, so $\|\mu_h\|_{\rm TV}=1/|Z_h|$. These are distinct statements about the geometry marginal, the holonomy marginal, and the full normalization (DS-G97s, DS-G97t, DS-G97u).


## A short lesson you can teach

<!-- CLAIMS: C-106 -->
**Draw the objects first.** Draw the circle and two attached tangent lines. Have someone put an arrow on each line and say aloud what must be specified before those arrows can be compared. Then draw a base point and two differently labeled fibers above it, one for tangent vectors and one for spinors. Both live over one point; the rule for how each set of components transforms tells you which object you are carrying (DS-G97b, DS-G97y, DS-G98a).

<!-- CLAIMS: C-107 -->
**Move one arrow around the square.** Start at the lower left corner of the plaquette figure. Ask a reader to point to the first arrow and locate its factor in the product. It is $U_{x\nu}^{-1}$, the rightmost factor, because matrix products act from right to left. After completing the circuit, the output and input live in the same fiber, so you can now compare them directly. This is the step that makes a loop useful as a curvature probe (DS-G97s, DS-G97y).

<!-- CLAIMS: C-108 -->
**Hide the link column.** Give a reader the four complex entries in the weight-table figure. Ask for the normalized weight assigned to the second coframe in this example. Sum its two entries to get $1/4$, then divide by $3/4$ to obtain $1/3$. Now ask for the joint weight of the second coframe together with the $+$ link. Return to the entry for the positive phase in the second row and divide its weight by $3/4$ to get $e^{i\pi/3}/3$. The marginal has already summed that entry with the $-$ entry. The difference between these two questions is the difference between a coframe marginal and a coupled measure (DS-G97w, DS-G98a).
