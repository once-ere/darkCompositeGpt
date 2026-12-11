# SL2 spin geometry, Haar measure and torsion

## Lorentz spin group

<!-- CLAIMS: C-001 -->
Set $G_{\rm Lor}=\mathrm{SL}(2,\mathbb C)=\{S:\det S=1\}$ and $\eta=\operatorname{diag}(1,-1,-1,-1)$. A real vector $x$ is represented by the Hermitian matrix $X=x^0I_2+\sum_{i=1}^3x^i\sigma_i$, where $\sigma_i$ are Pauli matrices. Its determinant is $x^{\mathsf T}\eta x$. Congruence $X\mapsto SXS^\dagger$ sends Hermitian matrices to Hermitian matrices and preserves their determinant. Its kernel is $\{\pm I_2\}$ because a kernel element is unitary from its action on $I_2$ and commutes with all Pauli matrices. The matrix $X$ for the unit future vector goes to $SS^\dagger>0$. Positive Hermitian matrices of determinant one produce all future unit vectors. The unitary stabilizer $\mathrm{SU}(2)$ supplies the spatial rotations, so the image is the full proper orthochronous Lorentz group (DS-G97b). [Baez, Week 162](https://math.ucr.edu/home/baez/week162.html).

<!-- CLAIMS: C-002 -->
Write $\operatorname{adj}_2X=(\operatorname{tr}X)I_2-X$. The Dirac matrix linear in $x$ has Weyl blocks
$$
\gamma[X]=
\begin{pmatrix}0&X\\\operatorname{adj}_2X&0\end{pmatrix},\qquad
D(S)=\operatorname{diag}\big(S,(S^\dagger)^{-1}\big).
$$
Then $D(S)\gamma[X]D(S)^{-1}=\gamma[SXS^\dagger]$ under the same Hermitian identification, and $D(S)^\dagger\gamma^0D(S)=\gamma^0$. The four matrices $\gamma^a$ have $\{\gamma^a,\gamma^b\}=2\eta^{ab}I_4$. Wolfram evaluates each of the 16 Clifford residuals and all finite lift residuals for its benchmark spin matrix exactly. Rust separately tests the Lorentz metric with a product of a boost and a rotation (DS-G97b).

## Independent compact gauge factor and matter channels

<!-- CLAIMS: C-003 -->
Take the independent compact group $\mathrm{SU}(2)_d$ and its real adjoint gauge field $A_\mu^a$. Use a canonically normalized adjoint scalar $\varphi^a$ with vacuum $v_d\delta^{a3}$ and derivative $D_\mu\varphi=\partial_\mu\varphi+g_d A_\mu\times\varphi$. The compact gauge mass matrix is $g_d^2v_d^2\operatorname{diag}(1,1,0)$, the Hessian of the quadratic gauge energy. The unbroken generator $(T_d^3)_{ab}=-i\epsilon_{3ab}$ has weights $-1,0,+1$. With the Abelian gauge rotation $e^{i\theta T_d^3}$, the charged component $\mathcal Z_\mu=(A_\mu^1-iA_\mu^2)/\sqrt2$ has weight $+1$, and its conjugate has weight $-1$. The signed coupling to $A_\mu^3$ is $g_d q_d$ for weight $q_d$. The mass is $m_{\mathcal Z}=g_d v_d$ for $g_d,v_d>0$. These are compact gauge charges, separate from intrinsic parity and Dirac particle number. For $g_d=0.4$ and $v_d=2$ the two nonzero squared masses are $0.64$ (DS-G97c).

<!-- CLAIMS: C-004 -->
The Dirac color index $A$ is in the real adjoint of the compact group. For a positive-energy pair with orbital angular momentum $L$, constituent spin $S_{\rm pair}$ and total angular momentum $J$, $J=0$ requires $L=S_{\rm pair}$. Ordinary parity of the two-particle wave function is $p_1p_2(-1)^L$, with intrinsic parities $p_i=\pm1$. In SL2.1 the particles are of one species and have the same intrinsic parity. Spin zero at $J=0$ therefore has even parity. An odd-parity $J=0$ remains possible with $L=S_{\rm pair}=1$. In the color singlet contraction the color tensor $\delta_{AB}$ is symmetric. The same-species spin singlet has antisymmetric spin exchange and even orbital exchange, and the $L=1$ triplet has symmetric spin exchange and odd orbital exchange. Each obeys Fermi antisymmetry. In SL2.2 opposite intrinsic parities give an odd-parity $L=S_{\rm pair}=J=0$ pair. For example the matrix $C_D\gamma^5$ on two spinors has even Dirac-basis parity apart from the intrinsic product. Here $C_D=i\gamma^2\gamma^0$ and $\gamma^5=i\gamma^0\gamma^1\gamma^2\gamma^3$. In SL2.3 the color-singlet bilinear $\sum_A\bar\psi_A i\gamma^5\psi_A$ is invariant under a common number phase and changes sign under parity. These are kinematic channel tests (DS-G97c).

## Noncompact radial integral

<!-- CLAIMS: C-005 -->
The unit future hyperboloid consists of $n=(\cosh r,\sinh r\,\hat{\mathbf n})$ with rapidity $r\ge0$ and a unit spatial direction $\hat{\mathbf n}$. The quotient by the compact stabilizer $\mathrm{SU}(2)$ has invariant density $d^3\mathbf n/n^0=\sinh^2r\,dr\,d\Omega$, with $d\Omega$ solid angle. Normalize the solid-angle and compact-stabilizer measures to mass one for the radial benchmarks. The Haar radial ball of radius $R$ has mass $(\sinh(2R)-2R)/4$. The positive radial damping $e^{-\epsilon\cosh r}$ at $\epsilon>0$ has total radial mass $K_1(\epsilon)/\epsilon$, with $K_1$ the modified Bessel function of the second kind. Indeed $x=\cosh r$ gives the integral of $e^{-\epsilon x}\sqrt{x^2-1}$ over $x\ge1$. Rescaling $y=\epsilon x$ and multiplying by $\epsilon^2$ gives a bounded integrand dominated by $y e^{-y}$, whose integral is one. This proves that the normalized damped Haar weight of every fixed rapidity ball tends to zero. The check concerns an undriven link and its positive normalization. A normalized interacting Lorentzian gauge measure and triangulation or lattice continuum limit require the action and their own convergence proof (DS-G97d).

## Algebraic Einstein–Cartan torsion

<!-- CLAIMS: C-006 -->
Use $R_{\rm phys}$ equal to minus the scalar obtained by contracting the connection commutator curvature $\partial_\mu\omega_\nu-\partial_\nu\omega_\mu+[\omega_\mu,\omega_\nu]$. The gravitational Lagrangian density is $e(R_{\rm phys}-2\Lambda_{\rm cos})/(2\kappa_{\rm grav})$ with coframe determinant $e>0$ and $\kappa_{\rm grav}=8\pi G_N>0$. Write $\omega=\omega_{\rm LC}+K$ with $\omega_{\rm LC}$ torsion-free and $K_{abc}$ the contorsion with all indices lowered, derivative slot first and $K_{abc}=-K_{acb}$. Take a minimally coupled Hermitian Dirac kinetic term with connection $+\omega_{\mu ab}\gamma^{ab}/4$, where $\gamma^{ab}=[\gamma^a,\gamma^b]/2$. Use $\epsilon_{0123}=+1$ and axial current $J_5^d=\sum_A\bar\psi_A\gamma^d\gamma^5\psi_A$ summed over color and species. The connection-linear Dirac term is $e K_{abc}\epsilon^{abcd}J_{5d}/4$. It follows from the anticommutator with $\gamma^{bc}$ and $\gamma^{[a}\gamma^b\gamma^{c]}=-i\epsilon^{abcd}\gamma_d\gamma^5$ (DS-G97e).

<!-- CLAIMS: C-007 -->
After discarding a Levi-Civita covariant divergence linear in $K$ with fixed boundary data, the curvature term for $K$ is $-eR_{\rm quad}/(2\kappa_{\rm grav})$, where
$$
R_{\rm quad}=\sum_{a,b,c=0}^3\eta^{aa}\eta^{bb}\eta^{cc}
(K_{aac}K_{bcb}-K_{bac}K_{acb}).
$$
Use the 24 lowered components $K_{abc}$ with $b<c$ as coordinates and fix $K_{acb}=-K_{abc}$. The Hessian per unit $e$ has determinant $256/\kappa_{\rm grav}^{24}$. Vary all 24 entries to find the unique stationary point and its on-shell local contact
$$
K_{abc}=-\frac{\kappa_{\rm grav}}4\epsilon_{abcd}J_5^d,\qquad
\mathcal L_{\rm contact}=\frac{3e\kappa_{\rm grav}}{16}J_5^aJ_{5a}.
$$
The stationary result holds for timelike and spacelike currents. The determinant tests invertibility of the algebraic connection equation. The boundary condition and stated curvature convention are part of the result. This calculation does not use a propagating Lorentz Yang–Mills field (DS-G97e).
