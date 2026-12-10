# Homogeneous pair response below threshold

## Projected shell

<!-- CLAIMS: C-001 -->
Use a zero-temperature, spatially homogeneous pairing saddle with fixed positive gap $d=|\Delta_0|$. Here $\Delta_0$ is the stationary auxiliary pair field of a single-channel, symmetric fermion shell. The energy $\xi$ relative to its Fermi surface varies over $[-\omega_c,\omega_c]$, with half-width $\omega_c>0$ and constant density of states $N_0$ for one paired branch. The positive quasiparticle energy is $E_\xi=\sqrt{\xi^2+d^2}$.

<!-- CLAIMS: C-006 -->
Use constant attraction $G_s>0$ and the stationarity condition $2/G_s=N_0\int_{-\omega_c}^{\omega_c}d\xi/E_\xi$ (DS-B05, DS-B09).

<!-- CLAIMS: C-002 -->
The two homogeneous pair fluctuations are the real and imaginary components about the real saddle. Their interband weights are $W_R=\xi^2/E_\xi^2$ and $W_I=1$. The off-diagonal response is odd in $\xi$ and integrates to zero for this symmetric shell (DS-B08). Each transition has energy $2E_\xi$ at zero total momentum.

## Real-frequency response

<!-- CLAIMS: C-003 -->
Continue the Euclidean quadratic kernel to retarded real frequency by replacing $\omega^2$ with $-(\Omega+i0)^2$, where the infinitesimal positive imaginary part picks the causal boundary value. For $0<\Omega<2d$ the denominator stays positive on the shell. Use the gap equation to eliminate the bare $2/G_s$ term and write (DS-B11)
$$
\begin{aligned}
I(\Omega)&=N_0\int_{-\omega_c}^{\omega_c}
  \frac{d\xi}{E_\xi(4E_\xi^2-\Omega^2)},\\
K_R(\Omega)&=(4d^2-\Omega^2) I(\Omega),\qquad
K_I(\Omega)=-\Omega^2 I(\Omega).
\end{aligned}
$$
Use $v=\xi/E_\xi$ and $s=\omega_c/\sqrt{\omega_c^2+d^2}$. Since $d\xi/E_\xi=dv/(1-v^2)$, the integral becomes $N_0\int_{-s}^s dv/(4d^2-\Omega^2+\Omega^2v^2)$. Put $u=\Omega/(2d)$ and $r=\sqrt{1-u^2}$. Its evaluation gives (DS-B11)
$$
K_R/N_0=\frac{2r}{u}\arctan(su/r),
\qquad
K_I/N_0=-\frac{2u}{r}\arctan(su/r).
$$
The signs are strictly positive for $K_R$ and strictly negative for $K_I$ throughout $0<u<1$. The diagonal responses $1/K_R$ and $1/K_I$ have no pole strictly inside that open interval. At $u=0$ the removable limits give $K_R/N_0=2s$ and $K_I/N_0=0$. The threshold limits are $K_R/(N_0r)\to\pi$ and $rK_I/N_0\to-\pi$, so the radial response $1/K_R$ has an inverse-square-root singularity at the continuum edge. These limits characterize the homogeneous projected kernel (DS-B11, DS-B12).

## Benchmarks and scope

<!-- CLAIMS: C-004 -->
For the example dark fine-structure constant $\alpha_d=0.1$, Fermi momentum $k_F=m_Z$, dark fermion mass $m_d=5m_Z$, and $\omega_c=0.02m_Z$, where $m_Z$ is the massive vector mass, the shell has $\lambda=N_0G_s=0.170766666242$. The single-quasiparticle energy minimum is $d/\omega_c=0.005725711710$ and the zero-momentum pair continuum begins at $2d/\omega_c=0.011451423420$ in this model (DS-B04, DS-B05, DS-B12).

<!-- CLAIMS: C-005 -->
The plotted curves use the dimensionless kernels above and sample $0\le u<1$ (DS-B11, DS-B12).

<!-- CLAIMS: C-007 -->
The ground and first excited states of the interacting microscopic theory, finite-momentum collective spectrum, and response to the massless gauge channel are **NOT COMPUTED** here.
