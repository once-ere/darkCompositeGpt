# Continuum finite-range gap and gauged pair vertex

<!-- CLAIMS: C-001 -->
Use a three-dimensional balanced two-species gas with mass $m_f=3$, renormalized band chemical potential $\mu_R=0.7356548841607255$, and dispersion $\xi_k=k^2/(2m_f)-\mu_R$. Treat the isotropic anomalous gap $\Delta(k)$ as real. Assume an instantaneous attractive finite-range pairing operator with couplings and masses $(g_j^2,M_j)=(4.2,1)$ and $(0.15,0.5)$. Keep the normal dispersion fixed. Take an Abelian common-number probe that assigns both constituents unit charge. At this level the probe is omitted from the equilibrium gap. The probe charge assignment is an input of this continuum effective model.

<!-- CLAIMS: C-002 -->
For $k,p$ the relative momentum magnitudes, the $s$-wave exchange is the angular average of $\sum_jg_j^2/(|\boldsymbol k-\boldsymbol p|^2+M_j^2)$. Its evaluation yields the continuum gap equation
$$
\begin{aligned}
v_s(k,p)&=\sum_j \frac{g_j^2}{4kp}
        \ln\frac{(k+p)^2+M_j^2}{(k-p)^2+M_j^2},\\
\Delta(k)&=\int_0^\infty\frac{p^2 dp}{2\pi^2}\,
 v_s(k,p)\frac{\Delta(p)}{2E_p}\tanh\frac{E_p}{2T},\quad
 E_p&=\sqrt{\xi_p^2+\Delta(p)^2}.
\end{aligned}
$$
At $T=0$ the factor $\tanh(E_p/(2T))$ is taken as one. The internal frequency sum is analytic. For the spatial continuum use the integrable momentum profile without a pairing shell, split the radial integration at $k_F=\sqrt{2m_f\mu_R}$, and map the upper interval by $p=k_F+x/(1-x)$ for $0<x<1$. The finite-cutoff sequence holds $g_j,M_j,m_f,\mu_R$ fixed. At cutoff $\Lambda=8,16,32,64$ the sampled $T=0$ gap at $k_F$ is $0.02155645$, $0.02187771$, $0.02191880$, and $0.02192402$. The finest Rust full-domain value is $0.0219248685$, with maximum collocation residual under $2\times10^{-12}$. The independent full-domain Wolfram result is $0.0219248947$. The normal linearized largest eigenvalue at $T=0.045$ is about $0.7070$, and it crosses one at $T\simeq0.0124193$ within the $s$-wave approximation. This crossing defines the linearized onset in the specified model (DS-B71).

<!-- CLAIMS: C-003 -->
To gauge the nonlocal pair, let $\boldsymbol s$ be its relative coordinate and $\boldsymbol R$ its center. The bilocal off-diagonal matrix element is $\Delta(\boldsymbol s)$, whose Fourier transform with phase $e^{-i\boldsymbol k\cdot\boldsymbol s}$ is the solved radial gap. Use the probe Fourier mode $e^{i\boldsymbol q\cdot\boldsymbol R}$ and the convention of $+\Delta$ in the upper off-diagonal Nambu matrix element. For a probe transformation $A\mapsto A+\nabla\vartheta$, attach the phase $\exp[i\int_{\boldsymbol R}^{\boldsymbol R+\boldsymbol s/2}A\cdot d\boldsymbol l+i\int_{\boldsymbol R}^{\boldsymbol R-\boldsymbol s/2}A\cdot d\boldsymbol l]$ and let the center order parameter transform by $e^{2i\vartheta(\boldsymbol R)}$. For straight paths, the scalar coefficient of $i\tau_2$ in the anomalous vertex is 
$$
W_i(\boldsymbol k,\boldsymbol q)=\int_0^{1/2}\!dt\,
 [\partial_i\Delta(\boldsymbol k+t\boldsymbol q)-\partial_i\Delta(\boldsymbol k-t\boldsymbol q)].
$$
Here $\tau_2$ is the second Pauli matrix and $\partial_i$ differentiates the momentum argument. Contracting by $q_i$ gives $\Delta(\boldsymbol k+\boldsymbol q/2)+\Delta(\boldsymbol k-\boldsymbol q/2)-2\Delta(\boldsymbol k)$. The center phase supplies the final $2\Delta(\boldsymbol k)$ in the anomalous Ward transformation. For transfer along $z$, a second prescription first follows $z$ and then goes transversely to each endpoint. It keeps $W_z$ and replaces $W_x$ by $[\partial_x\Delta(\boldsymbol k+\boldsymbol q/2)-\partial_x\Delta(\boldsymbol k-\boldsymbol q/2)]/2$ (DS-B72).

<!-- CLAIMS: C-004 -->
At $k_x=k_z=k_F/\sqrt2$, $k_y=0$, and $\boldsymbol q=+0.8\hat z$, the straight and bent $W_x$ are approximately $-2.988\times10^{-4}$ and $-5.424\times10^{-4}$, in the model's vertex units. The largest reported Rust longitudinal contraction residual is below $5\times10^{-13}$. Both transverse coefficients vanish for $k_z=0$ by reflection symmetry. The two gauge completions therefore give different finite-transfer anomalous transverse vertices at the same gap while obeying the same longitudinal identity (DS-B72).

<!-- CLAIMS: C-005 -->
In the zero-temperature static transverse limit $q\to0$, the two half-link phases cancel and the paramagnetic identity-vertex interband overlap vanishes at coincident momenta. The static transverse stiffness of the selected saddle is $K_T=n/m_f$, with total number density $n=\int d^3k/(2\pi)^3[1-\xi_k/E_k]$. At squared probe charge $e_d^2=0.15$, the static screening coefficient is $m_T^2=4\pi e_d^2 K_T\simeq0.19681$ in squared momentum units. The infinite-domain Wolfram density is $0.313239923$ and the highest-resolution Rust result is $0.313241626$. These values refer to the same finite-range pairing saddle and the uniform transverse response. The screened finite-transfer nonlocal current kernel with its second-order pair insertions, frequency-dependent feedback into $\Delta$, and the unique microscopic irreducible dark-sector vertex are **NOT COMPUTED** in this calculation (DS-B73).
