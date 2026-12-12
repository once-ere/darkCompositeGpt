# The off-shell current vertex from three spectral exchanges

## The common inverse and vertex

<!-- CLAIMS: C-001 -->
Use the same flat Euclidean Dirac field in all channels, with mass $m>0$, $N$ internal components, $\{\gamma_\alpha,\gamma_\beta\}=2\delta_{\alpha\beta}I_4$, and $S_0(P)=(m-i\slashed P)/(P^2+m^2)$. Here $\slashed P=\sum_\alpha\gamma_\alpha P_\alpha$ and the Euclidean $\gamma_5$ anticommutes with each $\gamma_\alpha$ and squares to one. The amplitude, phase and transverse vector scalar covariances $D_j(K^2)$, $j=\sigma,\pi,T$, are the positive spectral functions $\int d\mu_j(\nu)/(K^2+\nu)$ prescribed after Euclidean pole subtraction. The finite positive measures are in the variable $\nu$ of mass squared. The common factor $1/N$ is suppressed. The internal vector tensor is $T_{\alpha\beta}(K)=\delta_{\alpha\beta}-K_\alpha K_\beta/K^2$ (DS-B99q, DS-B99t, DS-B99z, DS-B98a).

<!-- CLAIMS: C-002 -->
For incoming and outgoing momenta $P,P'$, define $Q=P'-P$ and $W_\mu=S_0(P'-K)i\gamma_\mu S_0(P-K)-S_0(-K)i\gamma_\mu S_0(-K)$. The complete matrix of the first three-channel exchange is $\mathcal V_\mu/N$. The subtraction fixes its zero-momentum value at zero. It follows by varying each contribution $-M S_0 M'$ to the inverse in an external vector field, since the variation of the internal propagator is $-S_0(i\gamma_\mu)S_0$ (DS-B99t, DS-B99z, DS-B98a).

<!-- CLAIMS: C-003 -->
$$
 \mathcal V_\mu=\int \frac{d^4K}{(2\pi)^4}\left[
 D_\sigma(K^2) W_\mu+D_\pi(K^2)(i\gamma_5)W_\mu(i\gamma_5)
 -D_T(K^2)T_{\alpha\beta}(K)\gamma_\alpha W_\mu\gamma_\beta
 \right].
$$

<!-- CLAIMS: C-004 -->
All terms have a common integrable bound at finite external momenta. Near $K=0$ the massive propagators are bounded and each $D_j(K^2)$ is bounded by its spectral mass times $1/K^2$. At large $K$, Taylor comparison with the zero-momentum product gives $W_\mu=O(|K|^{-3})$. Joint removal of a uniformly bounded loop cutoff tending pointwise to one and an upper spectral mass limit therefore follows by dominated convergence (DS-B99q, DS-B99t, DS-B98a).

<!-- CLAIMS: C-005 -->
Use $S_0(P'-K)i\slashed Q S_0(P-K)=S_0(P-K)-S_0(P'-K)$ to contract the integral. At zero external momenta the subtraction is a first derivative of the inverse correction before integration. This gives $Q_\mu\mathcal V_\mu=\Sigma_R(P')-\Sigma_R(P)$, where $\Sigma_R$ is the first-order inverse correction multiplied by $N$ with its constant and linear terms subtracted at zero. The identity holds with all three exchanges, and the two sides are the absolutely convergent subtracted integrals (DS-B99t, DS-B99z, DS-B98a).

## Two transverse tests in symmetric off-shell kinematics

<!-- CLAIMS: C-006 -->
Set $P'=p e_4$ and $P=-p e_4$, with $e_i$ the Cartesian basis and $s=p^2$ for $p>0$. The transfer squared is $4s$. Define $v_\mu=-i\operatorname{tr}(\gamma_\mu\mathcal V_\mu)/4$ with no sum, and $b_1=-\operatorname{tr}(\gamma_4\gamma_1\mathcal V_1)/4$. The second trace selects the bivector $\gamma_4\gamma_1$ since its square is $-I_4$. The Ward contraction fixes $v_4$ to the combined wavefunction correction $N[A(s)-1]$. The endpoint Ward vertex has only the Dirac structure $i\gamma_\mu A(s)$ in this kinematics because $P'+P=0$. Thus $v_1-v_4$ and $b_1$ are transverse projections relative to that vertex (DS-B99t, DS-B99z, DS-B98a).

<!-- CLAIMS: C-007 -->
Let $k=|K|$ and $t=K_4/k$. The denominator before subtracting is $(m^2+k^2+s)^2-4k^2s t^2$. The Dirac numerator is the same for amplitude and phase. For direction one it equals $m^2+k^2-s-2k^2a$, with $a=(1-t^2)/3$ after averaging the spatial angles. For direction four it equals $m^2+k^2+s-2k^2t^2$. The vector numerators are $(m^2+k^2\mp s)(1+2a)-6k^2a$ for the perpendicular and parallel directions respectively, with $a=t^2$ in the parallel direction (DS-B99t, DS-B98a).

<!-- CLAIMS: C-008 -->
For the selected bivector the amplitude numerator is $2mp$ and the phase numerator is its negative. Indeed the even Dirac part of the raw amplitude product before the momentum integral is $m[p[\gamma_4,\gamma_1]-2K_1I_4]$. Conjugation by the two phase vertices reverses the even part and keeps the odd part. For the gauge exchange $\sum_\alpha\gamma_\alpha(\gamma_4\gamma_1)\gamma_\alpha=0$ in four dimensions, and projection of the remaining $K_\alpha K_\beta/K^2$ term gives the multiplier $(1-4t^2)/3$ after the spatial angular average. Hence the combined bivector integral has numerator $2mp[D_\sigma-D_\pi+D_T(1-4t^2)/3]$ over the same denominator, with each $D_j$ evaluated at $k^2$. Its subtraction at zero external momenta has zero bivector trace. The radial-angular measure is $k^3\sqrt{1-t^2}\,dk\,dt/(4\pi^3)$ for $-1\le t\le1$ (DS-B98a).

## Numerical checks

<!-- CLAIMS: C-009 -->
For the reference spectra with $m^2=1/4$ and pre-subtraction curvature and slopes $(a,b,c)=(0.05,0.02,0.01)$, at $s=1$ the combined traces are $v_1\simeq-2.52736143$, $v_4\simeq-0.17787335$ and $b_1\simeq-0.32163636$. At $s=4$ the Dirac transverse difference is approximately $-3.14702375$ and the bivector coefficient is approximately $-0.20951267$. Rust integrates the positive spectra. Wolfram independently subtracts the Euclidean poles of the spacelike inverses before performing the radial-angular integrals and checks the bivector trace with exact Clifford matrices. The parallel traces reproduce the wavefunction values from the first-order inverse (DS-B99q, DS-B99z, DS-B98a).

<!-- CLAIMS: C-010 -->
![Dirac and bivector transverse projections and their companion Ward trace (DS-B98a).](sl2_spectral_three_channel_vertex_figure.pdf)

<!-- CLAIMS: C-011 -->
This calculation gives the full first-exchange off-shell matrix at fixed internal mass and prescribed covariances. It leaves the feedback of the newly computed vertex into the spectral inputs and into the microscopic gap open (DS-B99z, DS-B98a).
