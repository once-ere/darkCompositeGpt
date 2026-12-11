# Revision 2 — competing states at unequal chemical potentials

## Reduced mixed-species shell

<!-- CLAIMS: C-001 -->
Take two equal-mass dark Dirac adjoints of opposite intrinsic parity with a uniform mixed-species spin-singlet gap. Fix their mean chemical potential and write $h_{\rm pop}=|\mu_+-\mu_-|/2$ for half their chemical potential difference. Keep the zero-temperature constant density of states $N_0$ and the hard, symmetric energy shell of half-width $\omega_c$ from the projected massive-zeugon calculation. Write $\lambda=N_0G_s>0$ for the dimensionless projected attraction. This comparison uses a uniform, zero-total-momentum gap in the grand-canonical ensemble.

## Normal, paired, and gapless branches

<!-- CLAIMS: C-002 -->
Let $x=|\Delta|/\omega_c$ be the gap, $b=h_{\rm pop}/\omega_c$ the mismatch, and $y$ a nonnegative shell energy in units of $\omega_c$. The two quasiparticle energies are $E(y)\pm b$ with $E(y)=\sqrt{y^2+x^2}$, in the same units. Occupying the negative-energy parts with $E(y)<b$ changes the potential. Relative to the normal state at the same mismatch, in units of $N_0\omega_c^2$, it is
$$
v(x,b)=\frac{x^2}{\lambda}-2\int_0^1 (E(y)-y)\,dy
       -2\int_0^1 \max(b-E(y),0)\,dy+b^2,\qquad 0\le b\le1 .
$$
For the fully gapped branch, $b<x_0=\operatorname{csch}(1/\lambda)$, the last integral vanishes and the stationary gap equals $x_0$. Its potential is $1-\sqrt{1+x_0^2}+b^2$. It crosses the normal energy at $b_c=x_0/\sqrt{1+\sqrt{1+x_0^2}}$. The balanced massive-zeugon benchmark has $1/\lambda=3\pi/\log 5$, giving $x_0=0.005725711710$ and $b_c=0.004048672986$ or $b_c/x_0=0.707103883524$ (DS-B04, DS-B05, DS-B28).

<!-- CLAIMS: C-003 -->
For a gapless stationary branch with $0<x<b$, let $a_b=\sqrt{b^2-x^2}$ denote its blocked interval endpoint. The gap integral is $\operatorname{arsinh}(1/x)-\operatorname{arsinh}(a_b/x)$ and must equal $1/\lambda$. Its derivative at fixed $b$ is $(b/a_b-1/\sqrt{1+x^2})/x$, so the potential curvature is strictly negative at this stationary point. For the benchmark where $x_0<1$, this branch exists between $b_N=e^{-1/\lambda}$, where the normal curvature changes sign, and $x_0$, where the blocked interval closes. At $b=0.6x_0$ its gap equals $0.002560649698$ in cutoff units and its curvature is about $-1.00005573$. Thus the minimum within this uniform constant-shell comparison is the gapped state below the crossing and the normal state above it (DS-B29).

<!-- CLAIMS: C-004 -->
The coexistence point compares grand potentials at fixed mismatch. Spatially modulated pairs, phase separation at fixed particle numbers, feedback on the exchange and density of states, and cosmological population imbalance are NOT COMPUTED here.
