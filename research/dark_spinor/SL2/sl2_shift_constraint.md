# Removing the coframe shift cutoff on regular lattice configurations

## Why the shift can be integrated exactly

<!-- CLAIMS: C-001 -->
Take a finite periodic four-dimensional cubic lattice with spacing $h$ and $N\ge2$ sites per direction, so there are $V=N^4$ sites. A coframe is a real invertible matrix taking coordinate components to local Lorentz components. Fix time gauge by aligning its future timelike first column with the time axis of the Lorentz frame. At each site its matrix can then be written as a block matrix $E=(s,\boldsymbol\beta^{\mathsf T};0,B)$ with $s>0$, shift $\boldsymbol\beta\in\mathbb R^3$, and real spatial block $B$ of positive determinant. The columns $B_k$ of $B$ are three spatial vectors. Starting with Lebesgue density in the coframe entries and dividing out the local boost orbit gives the coframe density $s^3ds\,d^3\beta\,d^9B$. The factor $s^3$ comes from the radial volume of the timelike column. The remaining rotation orbits are compact. A link carries a matrix of determinant one in $\mathrm{SL}(2,\mathbb C)$, with its Haar density, the invariant density of the group. Its Lorentz matrix acts on real Lorentz vectors. A plaquette $P_{\mu\nu}$ is the ordered transporter around a face in directions $\mu<\nu$, rooted at the coframe site (DS-G97f, DS-G98f).

<!-- CLAIMS: C-002 -->
In the pure Einstein–Cartan lattice phase, the coframe coefficient for frame indices $a<b$ and face $\mu<\nu$ is $\det E[(E^{-1})^\mu_a(E^{-1})^\nu_b-(E^{-1})^\mu_b(E^{-1})^\nu_a]$. This is the signed complementary minor obtained by deleting rows $a,b$ and columns $\mu,\nu$ from $E$. Let $R_{\mu\nu,ab}=L(P_{\mu\nu})^a{}_b-L(P_{\mu\nu})^b{}_a$ for spatial $1\le a<b\le3$, where $L$ is the Lorentz image of the plaquette. Define the spatial rotation vector $\rho_i=(R_{0i,23},-R_{0i,13},R_{0i,12})$ for $i=1,2,3$. The other curvature components multiply complementary minors that omit the time row. If the face is spatial and $a,b$ are spatial, the complementary minor uses the time column and therefore uses $s$ instead of the shift. The only shift-dependent terms are the spatial frame-index components on the time-space faces (DS-G97f, DS-G98f).

<!-- CLAIMS: C-003 -->
With $\gamma=h^2/(2\kappa)$ for gravitational coupling $\kappa>0$, the action is a shift-independent term plus $\gamma\sum_x\boldsymbol\beta(x)\cdot G(x)$. Its coefficient at each site is

<!-- CLAIMS: C-004 -->
$$
 G_j=\sum_{i,k=1}^3\epsilon_{ijk}\,\rho_i\cdot B_k,\qquad j=1,2,3,
$$

<!-- CLAIMS: C-005 -->
where $\epsilon_{ijk}$ is the totally antisymmetric symbol with $\epsilon_{123}=1$. This follows by expanding the signed two-by-two coframe minor for each time-space face. The cosmological volume term is also shift independent since $\det E=s\det B$. Rust verifies the identity by complementary minors with an off-diagonal spatial block. Wolfram differentiates the exact inverse-coframe contraction and verifies that the shift derivative is constant in the shift (DS-G98f).

## A local limit with all link variables integrated

<!-- CLAIMS: C-006 -->
Use a Gaussian shift regulator $\exp[-\tau\sum_x|\boldsymbol\beta(x)|^2/2]$ with $\tau>0$. For observables independent of $\boldsymbol\beta$, integrate all $m=3V$ shift components. The Gaussian Fourier transform gives $(2\pi)^m\delta_\tau(\gamma G)$, where $\delta_\tau(y)=(2\pi\tau)^{-m/2}\exp[-|y|^2/(2\tau)]$ is a normalized Gaussian on $\mathbb R^m$. Suppose the remaining test density is smooth and compactly supported where the derivative of $G$ in the link directions has rank $m$. A map of this rank is locally a coordinate projection after a smooth change of variables. Use a smooth partition of unity over finitely many such coordinate patches covering the support. Integrate out the coordinates tangent to the level set and obtain a smooth test density in $G$. Since $\delta_\tau$ tends to the Dirac delta distribution, the limit is $(2\pi)^m\gamma^{-m}$ times the density at $G=0$. Equivalently it is an integral over the constraint surface with the inverse normal Jacobian. This removes the shift regulator in regular patches while integrating all remaining links against their local Haar density. Compact support here controls the other directions (DS-G98f).

## Where the full-rank hypothesis holds

<!-- CLAIMS: C-007 -->
At identity links, vary the spatial rotation components of the links. Choose their common normalization so that a rotation field $A_{\mu,k}(x)$ has the first-order time-space plaquette coefficient $\rho_{i,k}=D_0 A_{i,k}-D_i A_{0,k}$. Here $D_\mu A(x)=A(x+\hat\mu)-A(x)$ is the forward lattice difference. This formula follows by expanding the four factors of an oriented plaquette to first order and taking its antisymmetric spatial entries. At $B=I_3$, Fourier transformation gives three shift constraints per mode with derivative of rank three when the time wave number is nonzero. Indeed, each of the three linear functionals $\sum_{i,k}\epsilon_{ijk} A_{i,k}$ can be set independently. At zero time wave number the derivative uses only $A_0$ and is a cross product with the spatial forward-difference symbol $(e^{ip_1}-1,e^{ip_2}-1,e^{ip_3}-1)$ for the spatial Fourier wave numbers $p_i$. It has rank two for a nonzero symbol and rank zero for the all-zero mode. At identity a first-order boost has spatial–time entries, so only rotations enter this spatial antisymmetric part of the derivative. The rank of a real matrix equals its rank after complexification. Counting Fourier modes gives exact rank $3N^4-N^3-2$ (DS-G98f).

<!-- CLAIMS: C-008 -->
Full rank holds at another family of identity-link configurations. At one time slice take $B=I_3$ everywhere, and at a second time slice take $B=\operatorname{diag}(1,2,3)$ everywhere, with any invertible positive-determinant spatial blocks on the other slices. If a shift array annihilates the derivative in every spatial rotation direction of every spatial link, discrete summation by parts in time shows that the matrix with entries $C_{ia}(x)=\sum_{j,k}\epsilon_{ijk}\beta_j(x)B_k^a(x)$ is constant in time at each spatial site. On the first slice it is antisymmetric. On the second it is an antisymmetric matrix with its columns multiplied by the distinct diagonal entries $1,2,3$. A matrix common to the two spaces must be zero: for off-diagonal entries, antisymmetry after the column multiplication forces their common antisymmetric factor times the difference of the two diagonal entries to vanish. Thus $C=0$ on every time slice. Since $B$ is invertible, this forces $\boldsymbol\beta=0$ at every site. The derivative with respect to spatial-link rotations alone therefore has rank $3N^4$. Its rank persists on an open neighbourhood in the general coframe and noncompact link variables (DS-G98f).

<!-- CLAIMS: C-009 -->
On the size-two periodic lattice, Rust and Wolfram find ranks $38$ and $48$ for the constant and varying examples. On the size-three lattice the ranks are $214$ and $243$. These are ranks of the full real-space shift derivative, obtained independently by pivot elimination and exact arithmetic, respectively (DS-G98f).

<!-- CLAIMS: C-010 -->
![Fraction of independent shift constraints for the two coframe families (DS-G98f).](sl2_shift_constraint_figure.pdf)

<!-- CLAIMS: C-011 -->
The result removes the entire shift integral on full-rank patches. The constant coframe configuration shows why that local argument gives no uniform control near the whole singular set. The unbounded spatial block and positive lapse, large boosts, and uniform estimates under refinement require additional analysis (DS-G98f).
