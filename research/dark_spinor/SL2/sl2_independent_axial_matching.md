# Independent axial matching for the SL2 phase and gap projections

## The local interaction

<!-- CLAIMS: C-001 -->
Let $e^a{}_\mu$ be an oriented invertible coframe, with positive determinant $e$ and Lorentz metric $\eta=\operatorname{diag}(1,-1,-1,-1)$. The independent spin connection differs from the torsion-free connection of this coframe by the contorsion $K_{abc}$, with all frame indices lowered and $K_{abc}=-K_{acb}$. Use $\varepsilon_{0123}=1$. For the Dirac field $\psi_A$ in the internal triplet, define $J_5^a=\sum_{A=1}^3\overline\psi_A\gamma^a\gamma^5\psi_A$ and $J_5^2=\eta_{ab}J_5^aJ_5^b$. Here $\gamma^5=i\gamma^0\gamma^1\gamma^2\gamma^3$, $\{\gamma^a,\gamma^b\}=2\eta^{ab}I_4$, and $\overline\psi=\psi^\dagger\gamma^0$. The axial current is invariant under a common vector phase of the spinors and under unitary rotations of the internal triplet after summing $A$. Under proper orthochronous Lorentz transformations it is a vector, and its square is parity even. The density $eJ_5^2$ is a local, diffeomorphism-covariant four-fermion operator (DS-G97b, DS-G97e, DS-B99m, DS-B99x).

<!-- CLAIMS: C-002 -->
Use the Einstein–Cartan curvature coefficient $1/(2\kappa_{\rm curv})$, with positive $\kappa_{\rm curv}$. The part of the action per unit coframe volume that depends on contorsion is $-R_{\rm quad}/(2\kappa_{\rm curv})+K_{abc}\varepsilon^{abcd}J_{5d}/4$, with the quadratic scalar (DS-G97e, DS-B99x).

<!-- CLAIMS: C-003 -->
$$
R_{\rm quad}=\sum_{a,b,c}\eta^{aa}\eta^{bb}\eta^{cc}
 (K_{aac}K_{bcb}-K_{bac}K_{acb}).
$$

<!-- CLAIMS: C-004 -->
With the stated curvature convention the unique stationary solution is $K_{abc}=-(\kappa_{\rm curv}/4)\varepsilon_{abcd}J_5^d$. Inserting it gives $3\kappa_{\rm curv}J_5^2/16$. The contorsion Hessian on the 24 independent entries is invertible for every positive finite $\kappa_{\rm curv}$. Rust tests the full gradient for timelike and spacelike currents. Wolfram verifies the polynomial identity in all current components and varies all 24 entries (DS-G97e, DS-B99x).

<!-- CLAIMS: C-005 -->
Allow a second positive matching coefficient $\kappa_{\rm ax}$. Add the following local counterterm density to the action (DS-B99x).

<!-- CLAIMS: C-006 -->
$$
 \delta\mathcal L=\frac{3e}{16}(\kappa_{\rm ax}-\kappa_{\rm curv})J_5^2 .
$$

<!-- CLAIMS: C-007 -->
This density uses only the spinors and the coframe, so the stationary equation and Hessian in contorsion retain their Einstein–Cartan expressions. The induced contact combined with the counterterm has coefficient $3\kappa_{\rm ax}/16$. The resulting pseudoscalar singlet coefficient in the flat three-component projection is $\kappa_{\rm ax}/16$, by the axial Fierz exchange and the one-third singlet projection. The pure coframe-and-link action at $\psi=0$ is exactly the starting action at the same curvature coupling (DS-G97e, DS-B99m, DS-B99x).

## Two matching conditions under refinement

<!-- CLAIMS: C-008 -->
In the all-coframe and all-link reference with Gaussian coframe damping $\delta_h$ and Haar rapidity damping $\epsilon_h$, the pure phase limit uses $\kappa_{{\rm curv},h}=\bar\kappa/(\delta_h\epsilon_h^4)$ with $\bar\kappa>0$. In the flat projection, let $\Lambda_{\psi,h}$ be the Pauli–Villars mass and prescribe a positive gap $m$. Define $\mathcal F(y)=\int_0^1da\int_0^1db/(y+a+b)$ for $y>0$, with $\mathcal F(0)=2\log2$. The regulated nonzero gap equation is $1=3\kappa_{{\rm ax},h}\Lambda_{\psi,h}^2\mathcal F(m^2/\Lambda_{\psi,h}^2)/(32\pi^2)$. This determines $\kappa_{{\rm ax},h}$ uniquely at each cutoff. It tends to zero as $\Lambda_{\psi,h}\to\infty$ while $\kappa_{{\rm ax},h}\Lambda_{\psi,h}^2\to16\pi^2/(3\log2)$. The preceding phase tuning and this gap tuning can therefore be imposed simultaneously on the two independent parameters. The distinction addresses the specific incompatibility of the shared bare parameter (DS-G98t, DS-B99m, DS-B99w, DS-B99x).

<!-- CLAIMS: C-009 -->
For example use $h=1/n$, $\bar\kappa=32$, $\delta_h=\epsilon_h=h$, $\Lambda_{\psi,h}=1/h$, set the cosmological term to zero, and hold $m=1/2$. This gives $\kappa_{{\rm curv},h}=32n^5$ and asymptotic relative residual $\kappa_{{\rm ax},h}/\kappa_{{\rm curv},h}\sim[\pi^2/(6\log2)]n^{-7}$. At $n=256$ that ratio is $3.293506721287\cdot10^{-17}$, with $\kappa_{{\rm ax},h}\simeq0.001158799660$. Perform the effective matching in terms of $\kappa_{\rm ax}$, since evaluating it by subtracting numbers of the order of $\kappa_{\rm curv}$ can lose the matched value at ordinary floating-point precision. In the independent contorsion check the timelike current $(1,1/4,0,0)$ and the spacelike current $(1/4,1,0,0)$ give matched contact values $\pm9/128$ for $\kappa_{\rm curv}=3,\ \kappa_{\rm ax}=2/5$ (DS-B99x).

<!-- CLAIMS: C-010 -->
![Curvature and axial coefficients in the two-parameter matching test (DS-B99x).](sl2_independent_axial_matching_figure.pdf)

<!-- CLAIMS: C-011 -->
The two-parameter deformation is a choice of a new local coefficient and requires its own matter renormalization condition. This calculation retains the established pure phase limit and the flat projected gap in their respective domains. It leaves the joint theory with fluctuating matter and links, the origin of the axial coefficient, and the transfer-dependent gap, screening and vertex outside the matching proof (DS-G98t, DS-B99m, DS-B99x).
