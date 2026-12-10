# Screened exchange in two charge-zero channels

## Assumptions and matrix

<!-- CLAIMS: C-001 -->
Use natural units. Consider two adjoint dark fermions of equal mass $m_d$ at equal Fermi momentum $k_F$. In a fixed spin-singlet sector let $|ij\rangle$ denote internal adjoint directions $i,j\in\{1,2,3\}$ for the two species. The charge-zero channels retained are $|P\rangle=(|11\rangle+|22\rangle)/\sqrt2$ and $|N\rangle=|33\rangle$. The state $|P\rangle$ combines opposite custodial charges and has zero total charge. In this normalized basis, massive-vector exchange has zero diagonal entries and off-diagonal group factor $-\sqrt2$. The residual Abelian exchange has group factor $-1$ on $|P\rangle$ and zero on $|N\rangle$ (DS-G12).

<!-- CLAIMS: C-002 -->
Use the static Born propagator with zeugon mass $m_Z$ and introduce an independent positive screening parameter $m_s$ in the residual Abelian propagator. These are masses in the momentum denominators. Set $\alpha_d=g_d^2/(4\pi)$ for dark gauge coupling $g_d$. For momentum transfer squared $2k_F^2(1-z)$, where $z$ is the cosine of the scattering angle, the $S$-wave magnitude from a unit group factor is (DS-B13)
$$
J(m)=\frac12\int_{-1}^1 \frac{4\pi\alpha_d}{m^2+2k_F^2(1-z)}\,dz
=\frac{\pi\alpha_d}{k_F^2}\log(1+4k_F^2/m^2).
$$
The negative of the potential matrix in the retained basis is $\mathcal G=\left(\begin{smallmatrix}a&b\\b&0\end{smallmatrix}\right)$, where $a=J(m_s)$ and $b=\sqrt2 J(m_Z)$. Positive eigenvalues of $\mathcal G$ correspond to attraction.

## Eigenchannels and benchmark

<!-- CLAIMS: C-003 -->
The determinant is $-b^2$. The eigenvalues and a unit eigenvector for the attractive channel are (DS-B13)
$$
G_\pm=\frac{a\pm\sqrt{a^2+4b^2}}2,\qquad
v_+=\frac{(G_+,b)^{\mathsf T}}{\sqrt{G_+^2+b^2}} .
$$
Hence the two eigenchannels have opposite signs for $b>0$. The squared coefficient of $|P\rangle$ in $v_+$ is $|v_P|^2$. With massive exchange alone, projecting onto the compact singlet $(\sqrt2|P\rangle+|N\rangle)/\sqrt3$ yields $2\sqrt2 b/3$. This reproduces the tree-level singlet strength $4\pi\alpha_d\log(1+4k_F^2/m_Z^2)/(3k_F^2)$ (DS-B04, DS-B13).

<!-- CLAIMS: C-004 -->
As an illustrative single-eigenchannel reduction, retain $G_+$ and use a constant uniform gap with half-width $\omega_c$ and density of states $N_0=m_dk_F/(2\pi^2)$ for one paired branch. The shell gap formula is $d_+/\omega_c=1/\sinh(1/\lambda_+)$ with $\lambda_+=N_0G_+$ (DS-B05, DS-B14).

<!-- CLAIMS: C-005 -->
At $\alpha_d=0.1$, $k_F=m_Z$, $m_d=5m_Z$, $m_s=0.5m_Z$, and $\omega_c=0.02m_Z$, use $m_Z$ as the mass unit. The examples give $m_Z^2G_+=1.287277328680$, $m_Z^2G_-=-0.397197105906$, $|v_P|^2=0.764201166993$, $\lambda_+=0.326071156545$ and $d_+/\omega_c=0.093340887044$. The sensitivity curve holds the other parameters fixed and samples $0.125\le m_s/m_Z\le2$. At the three checked masses $m_s/m_Z=0.125,0.5,2$ the gap and $|v_P|^2$ increase as screening weakens (DS-B14).

## Scope

<!-- CLAIMS: C-006 -->
The screening mass is an input of this calculation. Self-consistent screening, the full coupled gap equations, and the survival of an isolated collective excitation in the full model are **NOT COMPUTED**.
