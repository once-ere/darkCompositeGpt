# Quantum measure and cutoff limit for a reduced Cartan volume clock

<!-- CLAIMS: C-001 -->
Take the regular $f=b=0$ branch of the interacting Cartan action, reduce the vacuum torsion constraint, and choose a homogeneous diagonal Bianchi I metric on a torus. This minisuperspace keeps the overall logarithmic scale $\alpha$ and two anisotropies $\beta_+,\beta_-$. In the usual $(-+++)$ Einstein–Hilbert convention let $N$ be the lapse, $M_P^2=1/(8\pi G)>0$ the gravitational coefficient, $V_0$ the coordinate torus volume, and $\Lambda_E>0$ the cosmological term. This calculation assumes an expanding branch and does not retain inhomogeneous connection or metric modes.

<!-- CLAIMS: C-002 -->
The spatial metric has diagonal entries $\exp[2(\alpha+\beta_i)]$, with $(\beta_1,\beta_2,\beta_3)=(\beta_++\sqrt3\beta_-,\beta_+-\sqrt3\beta_-,-2\beta_+)$. With $\hbar=1$, the homogeneous action in coordinate time $t$ is
$$
S= M_P^2 V_0\int dt\, e^{3\alpha}\left[
\frac{3}{N}(-\dot\alpha^2+\dot\beta_+^2+\dot\beta_-^2)-N\Lambda_E\right].
$$
The three eigenvalues of the extrinsic curvature are $(\dot\alpha+\dot\beta_i)/N$, so the kinetic term follows by subtracting the squared trace from the trace of the square. Let $p_\alpha,p_+,p_-$ denote the conjugate momenta and $p=(p_+,p_-)$. After absorbing the positive lapse coefficient, the single constraint is $\mathcal H=-p_\alpha^2+|p|^2+\lambda e^{6\alpha}=0$ with $\lambda=12(M_P^2V_0)^2\Lambda_E$. The proper positive lapse fixes the expanding root $p_\alpha=-\sqrt{|p|^2+\lambda e^{6\alpha}}$ (DS-G99p).

<!-- CLAIMS: C-003 -->
In the gauge $\alpha=t$, $|\{\alpha,\mathcal H\}|=2|p_\alpha|$ cancels the delta-root Jacobian exactly on the chosen sheet. The reduced measure at each time slice is $d\beta_+\,d\beta_-\,dp_+\,dp_-$, with the conventional phase-space normalization, and the true Hamiltonian is $H_\alpha(p)=\sqrt{|p|^2+\lambda e^{6\alpha}}$. Momentum-space evolution between two values $\alpha_1,\alpha_2$ is multiplication by $U(p)=\exp[-i\int_{\alpha_1}^{\alpha_2}H_s(p)\,ds]$, where $H_s$ means the same Hamiltonian at $\alpha=s$. The multiplication factors have unit modulus and compose on successive clock intervals (DS-G99p).

<!-- CLAIMS: C-004 -->
For an explicit cutoff removal, insert a momentum projection $\mathbf 1_{|p|\le P}$ into the evolution. For any square-integrable wave function $\psi$, the squared norm of the difference from unprojected evolution is exactly $\int_{|p|>P}|\psi(p)|^2d^2p$, which tends to zero. For $\psi(p)=\pi^{-1/2}\exp(-|p|^2/2)$ the squared error is $e^{-P^2}$. At $\lambda=1$ from $\alpha=-0.3$ to $0.4$ the unprojected overlap $\langle\psi,U\psi\rangle$ is $0.340673416813-0.919259552474i$. The composition and cutoff checks concern the homogeneous two-anisotropy Hilbert space. The interacting full-field ultraviolet cutoff limit and global $\mathrm{SU}(2,2)$ measure are **NOT COMPUTED** (DS-G99p).
