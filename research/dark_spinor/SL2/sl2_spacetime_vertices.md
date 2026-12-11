# Conserving vertices for a gap that depends on frequency and momentum

## The gauge-covariant quadratic model

<!-- CLAIMS: C-001 -->
Use the flat Euclidean particle–hole block of two fermions with opposite Abelian charges. The first entry describes a particle of one species, and the second describes a hole of the other species. A hole has the opposite charge of its missing particle, so both entries of the block carry the same charge. Normalize this common charge to one. Write $P=(p_0,\mathbf p)$ for the Euclidean frequency and spatial momentum, and use Fourier waves $e^{iP\cdot x}$. The quadratic inverse propagator is
$$
 M(P)=ip_0 I_2-\xi(\mathbf p)\tau_3-\Delta(P)\tau_1,\qquad
 \xi(\mathbf p)=\frac{|\mathbf p|^2-k_F^2}{2m}.
$$
Here $I_2$ is the identity, $\tau_1=\bigl(\begin{smallmatrix}0&1\\1&0\end{smallmatrix}\bigr)$ and $\tau_3=\operatorname{diag}(1,-1)$, $m>0$ is the mass, $k_F$ is the reference Fermi momentum, and $\Delta(P)$ is the real gap in this quadratic model. Write $G(P)=M(P)^{-1}$. A gap that depends on momentum or frequency gives a kernel between distinct spacetime points in the quadratic action (DS-B97, DS-B99c).

<!-- CLAIMS: C-002 -->
Choose the straight segment from the incoming coordinate $y$ to the outgoing coordinate $x$. Multiply the kernel by the Abelian Wilson factor $\exp(i\int_y^x A_\mu\,dz^\mu)$, where $A_\mu$ is the gauge potential and the integral follows the segment. With $\psi\mapsto e^{i\alpha}\psi$ for the two-component field and $A_\mu\mapsto A_\mu+\partial_\mu\alpha$, this factor contributes $e^{i\alpha(x)-i\alpha(y)}$, which compensates the phases of the bilinear at its two ends. The path is a choice of gauge completion of the quadratic kernel. It specifies the response to a spatially varying field as well as the propagator at zero field (DS-B97, DS-B99c).

## One and two gauge insertions

<!-- CLAIMS: C-003 -->
Let $Q$ be the incoming gauge momentum and $P$ the midpoint of the two fermion momenta. Define the one-insertion vertex $\Gamma_\mu$ as minus the coefficient of $A_\mu$ in the inverse propagator. Define $\Gamma_{\mu\nu}$ as the coefficient of the second derivative with respect to the gauge field, so the quadratic Taylor term has a factor of one half. For two gauge momenta $Q$ and $R$, the fermion momenta are $P\pm(Q+R)/2$. Parametrizing the Wilson segment by $t\in[-1/2,1/2]$ gives
$$
 \Gamma_\mu(P;Q)=\int_{-1/2}^{1/2}\partial_\mu M(P+tQ)\,dt,\qquad
 \Gamma_{\mu\nu}(P;Q,R)=\int_{-1/2}^{1/2}\int_{-1/2}^{1/2}\partial_\mu\partial_\nu M(P+tQ+uR)\,dt\,du .
$$
Here $\partial_\mu$ differentiates the corresponding momentum component. In a uniform field the Wilson factor shifts the momentum to $P-A$, fixing the two signs. The two-insertion vertex comes from two independent positions on the same segment. In a current response it is the contact term, which couples two gauge fields directly to one fermion bilinear (DS-B99c).

<!-- CLAIMS: C-004 -->
The **Ward identities** are the contraction rules expressing gauge invariance. Contract with $Q$ and integrate the total derivative with respect to $t$. This gives
$$
 Q^\mu\Gamma_\mu(P;Q)=M(P+Q/2)-M(P-Q/2),
$$
$$
 Q^\mu\Gamma_{\mu\nu}(P;Q,R)=\Gamma_\nu(P+Q/2;R)-\Gamma_\nu(P-Q/2;R).
$$
Repeated Euclidean component indices are summed. A direction $j$ with $Q_j=0$ is a transverse probe direction. Its anomalous vertex, the coefficient of $\tau_1$, has the contribution $-\int_{-1/2}^{1/2}\partial_j\Delta(P+tQ)\,dt$. For the straight path this supplies a transverse term for a spatial-momentum-dependent gap even at fixed charge normalization. The Ward identities constrain the contracted vertices. Restricting the gap to frequency alone removes this spatial derivative (DS-B97, DS-B99c).

## A cutoff-free change of the polarization

<!-- CLAIMS: C-005 -->
Consider the response at a given $Q$ for the gap $\Delta(P)=\Delta_0+d e^{-|P|^2}$, where $\Delta_0,d>0$ and the width has been set to one in model units. Compare with the constant gap $\Delta_0$ at the same mass and charge. The polarization is the quadratic derivative of $-\log\det M$ in the gauge field. Its integrand is the trace over the two fermion components of a product with two single vertices, minus the contact:
$$
 \operatorname{tr}\bigl[G(P+Q/2)\Gamma_\mu(P;Q)G(P-Q/2)\Gamma_\nu(P;-Q)
     - G(P)\Gamma_{\mu\nu}(P;Q,-Q)\bigr].
$$
Take the difference between the two gaps before integrating over $P\in\mathbb R^4$ with measure $d^4P/(2\pi)^4$. The inverses are bounded for real $P$ because both gaps have a positive lower bound. Any difference of single or contact vertices has Gaussian decay at fixed transfer, since its extra derivatives come from $e^{-|P|^2}$. The difference of propagators has the same property by the inverse-matrix identity. The other factors grow at most polynomially. Thus the difference of polarizations is absolutely integrable. Contracting the product term with $Q$ replaces its two propagators and the contracted vertex by $G(P-Q/2)-G(P+Q/2)$. Translating the integration variable in the difference gives exactly the contraction of the contact term via the second Ward identity. Hence the polarization change is transverse to $Q$. This is a regulator-independent difference inside the specified quadratic model. It leaves the baseline polarization and its renormalization conditions to be fixed separately (DS-B99c).

## Numerical check of the new transverse terms

<!-- CLAIMS: C-006 -->
Choose $d=0.04$, midpoint $P=(0,0,1/4,0)$ and transfer $Q=(1/2,q_1,0,0)$. In direction 2 the anomalous term in $\Gamma_2$ is positive. At $q_1=1$ its value is approximately $0.01700177$, and the coefficient of $\tau_1$ in $\Gamma_{22}(P;Q,-Q)$ is approximately $0.05484627$. Rust integrates one or two Wilson parameters directly. Wolfram reduces the two-parameter integral to the difference of the parameters with weight $1-|t|$ on $[-1,1]$. The two codes also check the contracted identities with general probe components. This calculation specifies the conserving vertex and contact for a prescribed nonlocal gap and one path convention. The full microscopic interaction must supply the transverse dynamics and the self-consistent gap (DS-B99c).

<!-- CLAIMS: C-007 -->
![Anomalous transverse vertex and contact induced by the momentum dependence of the trial gap.](sl2_spacetime_vertices_figure.pdf)
