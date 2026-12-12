# Auxiliary contorsion damping with independent axial matching

## The conditional Gaussian with a running coupling

<!-- CLAIMS: C-001 -->
Fix a smooth invertible coframe $e^a{}_\mu(x)$ of positive determinant $v(x)$ on a compact four-dimensional coordinate region tiled by cells of spacing $h$. Assume $v$ is bounded away from zero. At each cell set $s_x=h^4v(x)$ and use the 24 real independent contorsion entries $K_{abc}$ with derivative slot first and $b<c$. The Lorentz metric is $\eta=\operatorname{diag}(1,-1,-1,-1)$, and $\varepsilon_{0123}=1$. For smooth real external axial current $J^a(x)$ put $J_d=\eta_{de}J^e$, $J_E^2=\sum_a(J^a)^2$, and $J_M^2=\sum_{a,b}\eta_{ab}J^aJ^b$. The subscript $E$ here denotes an ordinary sum of squares in the frame in which the cutoff is imposed. Let $H_0$ be the Hessian at unit curvature coefficient of
$-\tfrac12\sum_{a,b,c}\eta^{aa}\eta^{bb}\eta^{cc}(K_{aac}K_{bcb}-K_{bac}K_{acb})$.
The source vector $\ell(J)$ is the coefficient of the contorsion entries in $K_{abc}\varepsilon^{abcd}J_d/4$. The curvature coupling is $\kappa_{\rm curv}>0$ and the independent matched contact coefficient is $3\kappa_{\rm ax}/16$ (DS-G97g, DS-B99x, DS-G98v).

<!-- CLAIMS: C-002 -->
Damp the finite-dimensional integral by $\exp[-s_x\rho_h |K|^2]$, where $|K|^2$ is the sum of squares of the independent lowered coordinate entries and $\rho_h>0$. Divide by the integral with zero source at the same cell and multiply by the independent counterterm phase $\exp[i s_x(3/16)(\kappa_{\rm ax}-\kappa_{\rm curv})J_M^2]$. The precision matrix relative to $s_x$ is $2\rho_h I-iH_0/\kappa_{\rm curv}$. In the four axial source directions, the source at a single unit component of $J^a$ has squared Euclidean norm $3/4$ and eigenvalue $-2\eta_{aa}$ for $H_0$. Different components have disjoint support in the independent coordinates. Thus completing the square in the damped integral evaluates the current ratio without taking an oscillatory limit first (DS-G97g, DS-G98v).

## The two limits of the damping error

<!-- CLAIMS: C-003 -->
Define $I_{E,h}=\sum_x s_x J_E(x)^2$ and $I_{M,h}=\sum_x s_x J_M(x)^2$. Here $J_E(x)^2$ and $J_M(x)^2$ denote the quadratic forms just defined. As $h$ decreases they tend to their coframe-weighted integrals. Put $r_h=\rho_h\kappa_{{\rm curv},h}$. The logarithm of the product of the matched current ratios is the Gaussian exponent with its branch fixed continuously from zero current (DS-B99x, DS-G98v).

<!-- CLAIMS: C-004 -->
$$
 \log Z_h[J]=\frac{3i\kappa_{{\rm ax},h}}{16} I_{M,h}
 -\frac{3}{16}\left[
    \frac{\kappa_{{\rm curv},h}r_h}{1+r_h^2} I_{E,h}
   +i\frac{\kappa_{{\rm curv},h}r_h^2}{1+r_h^2} I_{M,h}
 \right].
$$

<!-- CLAIMS: C-005 -->
Assume $\kappa_{{\rm curv},h}\to\infty$ and $\rho_h\to0$. If $\rho_h\kappa_{{\rm curv},h}^2\to\lambda<\infty$, then $r_h\to0$ and the factor relative to the desired matched phase tends to $\exp[-3\lambda I_E/16]$. For a nonzero smooth current this factor tends to one precisely when $\rho_h\kappa_{{\rm curv},h}^2\to0$. To see necessity, note that the coefficient of $I_{E,h}$ in the real loss is $1/[(\rho_h\kappa_{{\rm curv},h}^2)^{-1}+\rho_h]$. If $\rho_h\kappa_{{\rm curv},h}^2$ stays bounded below on a subsequence, then so does the real loss there. If the product tends to infinity, the ratio has modulus tending to zero (DS-G98v).

<!-- CLAIMS: C-006 -->
When $\kappa_{{\rm ax},h}\to0$, recovering the phase as an absolute limit can hide a regulator effect of the order of the matched contact. To make the logarithmic error $o(\kappa_{{\rm ax},h})$ for the source functional one needs $\rho_h\kappa_{{\rm curv},h}^2=o(\kappa_{{\rm ax},h})$. The real coefficient supplies necessity and then $r_h\to0$ supplies the imaginary estimate. At the relative critical rate $\rho_h\kappa_{{\rm curv},h}^2/\kappa_{{\rm ax},h}\to\lambda$, the real error divided by $\kappa_{{\rm ax},h}$ tends to $-3\lambda I_E/16$ and the imaginary error divided by it tends to zero. For the path with $\kappa_{{\rm curv},h}=32h^{-5}$ and the axial gap held fixed at $m=1/2$ with fermion regulator mass $1/h$, the absolute rate is $\rho_h=o(h^{10})$ and the relative rate is $\rho_h=o(h^{12})$. These rates refer to the damping divided by cell volume, as defined in the Gaussian precision (DS-B99x, DS-G98v).

## Replay and scope

<!-- CLAIMS: C-007 -->
Take unit volume and the constant current $(1,1/2,0,0)$, with $I_E=5/4$ and $I_M=3/4$. With coefficient $\lambda=1$, the real log error tends to $-15/64$ on the absolute critical path. The real log error divided by $\kappa_{\rm ax}$ tends to $-15/64$ on the relative critical path. At $h=1/256$ on the relative critical path, the phase error divided by $\kappa_{\rm ax}$ is about $-4.63149\cdot10^{-18}$. Rust evaluates the reduced exact formula in a form that preserves the small residual. Wolfram constructs the 24-dimensional precision from the quadratic action, verifies the four eigenvectors and evaluates the Gaussian with enough digits to subtract the two large phases (DS-G98v).

<!-- CLAIMS: C-008 -->
![Positive loss in log modulus for three damping rates on the running-coupling path (DS-G98v).](sl2_running_contorsion_damping_figure.pdf)

<!-- CLAIMS: C-009 -->
This calculation is conditional on a prescribed coframe and current, with a separate Gaussian normalization in each cell. It controls that auxiliary integral under joint refinement and damping removal. The link Haar measure and an unnormalized integration over fluctuating coframes require their own estimates (DS-G97g, DS-B99x, DS-G98v).
