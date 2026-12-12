# Axial stiffness and the local auxiliary matching integral

## An affine change of contorsion variables

<!-- CLAIMS: C-001 -->
In an oriented orthonormal Lorentz frame use $\eta=\operatorname{diag}(1,-1,-1,-1)$ and $\varepsilon_{0123}=1$. Write $K_{abc}$ for the contorsion, with derivative slot first and $K_{abc}=-K_{acb}$, and $J^a$ for a real external axial current. Define its axial contorsion coordinate $S^d=-\varepsilon^{abc d}K_{abc}/6$, with $\varepsilon^{abc d}$ obtained by raising indices with $\eta$. Thus $K_{abc}=\varepsilon_{abcd}S^d+C_{abc}$, with $\varepsilon^{abc d}C_{abc}=0$. Write $X\cdot Y=\eta_{ab}X^aY^b$. The curvature coefficient is $1/(2\kappa_{\rm curv})$ and the desired axial coefficient is $3\kappa_{\rm ax}/16$, with both couplings positive (DS-G97e, DS-B99x, DS-G98w).

<!-- CLAIMS: C-002 -->
The curvature quadratic in this convention is $-R_{\rm quad}/(2\kappa_{\rm curv})$, where
$R_{\rm quad}=\sum_{abc}\eta^{aa}\eta^{bb}\eta^{cc}(K_{aac}K_{bcb}-K_{bac}K_{acb})$.
Inserting the decomposition gives the complement quadratic at $C$ and the axial part $-3S\cdot S/\kappa_{\rm curv}$. The mixed contraction in the first term is zero by repeated indices on the alternating tensor. The mixed contraction in the second term selects the total antisymmetrization of $C$, which is zero. The axial source is $-3S\cdot J/2$. These expressions use the fixed coframe volume density as a common factor (DS-G97e, DS-G98w).

<!-- CLAIMS: C-003 -->
The direct contact term adds $3(\kappa_{\rm ax}-\kappa_{\rm curv})J\cdot J/16$. An auxiliary stiffness version instead adds $-3(\kappa_{\rm ax}^{-1}-\kappa_{\rm curv}^{-1})S\cdot S$. Both axial actions complete to a square plus $3\kappa_{\rm ax}J\cdot J/16$. If $S_{\rm curv}$ and $S_{\rm ax}$ denote the axial coordinates in the direct and stiffness versions, respectively, the actions agree under the map (DS-B99x, DS-G98w).

<!-- CLAIMS: C-004 -->
$$
 S_{\rm curv}+\frac{\kappa_{\rm curv}}4 J
 =\sqrt{\frac{\kappa_{\rm curv}}{\kappa_{\rm ax}}}
       \left(S_{\rm ax}+\frac{\kappa_{\rm ax}}4 J\right),
 \qquad C_{\rm curv}=C_{\rm ax}.
$$

<!-- CLAIMS: C-005 -->
The affine Jacobian is $(\kappa_{\rm curv}/\kappa_{\rm ax})^2$, since four independent directions are scaled. It is independent of the current and coframe. Consequently at fixed cell volume the direct vacuum Fresnel integral is this Jacobian times the stiffness vacuum Fresnel integral, and the source-normalized ratios coincide. These are Abel limits with Lebesgue measure as the reference. To verify the undamped determinants, use the 24 lowered frame entries with $b<c$. The axial eigenvalues of the original Hessian are $-2/\kappa_{\rm curv}$ and three copies of $2/\kappa_{\rm curv}$. The stiffness version replaces the curvature coefficient in those four eigenvalues by $\kappa_{\rm ax}$, with the other twenty kept at their curvature values. Therefore its determinant is $256/(\kappa_{\rm curv}^{20}\kappa_{\rm ax}^4)$. The positive and negative eigenvalue counts remain twelve each, so the Abel-limit vacuum integral for cell volume $s$ is $(2\pi)^{12}\kappa_{\rm curv}^{10}\kappa_{\rm ax}^2/(16s^{12})$ (DS-G97g, DS-G98w).

## Centered damping in the two coordinates

<!-- CLAIMS: C-006 -->
A centered positive regulator in either set of variables is $\exp[-s\rho_h\sum_{a,b<c}K_{abc}^2]$ at a cell, where the norm is Euclidean in the 24 chosen coordinates. The affine map carries centered damping into a translated and anisotropic quadratic. Its four-dimensional axial subspace and the complement are perpendicular for this norm. Thus the stiffness ratio with its own centered damping can be computed from the four axial eigenvalues alone, since the other twenty Gaussian integrals cancel between the source and vacuum. With $J_E^2=\sum_d(J^d)^2$, $J_M^2=J\cdot J$, and $r_{\rm ax}=\rho_h\kappa_{\rm ax}$, its log at one cell is (DS-G98v, DS-G98w).

<!-- CLAIMS: C-007 -->
$$
 \log Z_{\rm ax}[J]
 =-\frac{3s\kappa_{\rm ax}}{16}
     \frac{r_{\rm ax}J_E^2-iJ_M^2}{1+r_{\rm ax}^2}.
$$

<!-- CLAIMS: C-008 -->
For smooth prescribed currents and coframes, summation over $s=h^4e$ gives the usual volume-weighted Riemann integral. Relative accuracy in the coefficient $\kappa_{\rm ax}$ for all such sources requires $r_{\rm ax}\to0$: the real loss divided by $\kappa_{\rm ax}$ is of order $r_{\rm ax}/(1+r_{\rm ax}^2)$ and the phase error divided by $\kappa_{\rm ax}$ is of order $r_{\rm ax}^2/(1+r_{\rm ax}^2)$ for sources with nonzero volume integral of the Lorentz square. This condition holds for fixed volume-normalized damping $\rho_h$ when $\kappa_{\rm ax}\to0$, even while $\kappa_{\rm curv}$ diverges. The relative rate in the direct counterterm coordinates instead involves $\rho_h\kappa_{\rm curv}^2/\kappa_{\rm ax}$ (DS-G98v, DS-G98w).

## Replay and scope

<!-- CLAIMS: C-009 -->
At $\kappa_{\rm curv}=4$, $\kappa_{\rm ax}=1$ the exact Hessian determinant is $1/4294967296$ and the affine Jacobian is $16$. At unit cell volume with $J=(1,1/2,0,0)$ and $\rho_h=1/4$, direct inversion of the 24-dimensional stiffness precision gives $-15/272+9i/68$ for the log ratio. On the refinement path with $\kappa_{\rm curv}=32h^{-5}$, $\rho_h=1/\kappa_{\rm curv}$ and axial matching at $m=1/2$ with regulator mass $1/h$, the same unit-volume current at $h=1/256$ has real log loss about $4.1231686\cdot10^{12}$ in the direct coordinates and $8.9449558\cdot10^{-21}$ in the stiffness coordinates. Rust checks the affine action with nonzero complement components. Wolfram verifies the polynomial equivalence and computes the full determinant and precision (DS-B99x, DS-G98v, DS-G98w).

<!-- CLAIMS: C-010 -->
![Log-modulus loss in the two centered damping prescriptions along the same refinement path (DS-G98w).](sl2_axial_stiffness_equivalence_figure.pdf)

<!-- CLAIMS: C-011 -->
This equivalence concerns the auxiliary contorsion Lebesgue integral. The stiffness term changes the off-shell connection action when no sources are present. A finite-spacing Haar link integral would need its own change of variables or matching argument. The unnormalized coframe weight also still contains the cell-volume factor $s^{-12}$ in the frame-component measure (DS-G97g, DS-G98w).
