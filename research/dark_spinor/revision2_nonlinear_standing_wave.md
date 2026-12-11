# Revision 2 nonlinear standing-wave trial

<!-- CLAIMS: C-001 -->
Use the zero-temperature reduced shell of the plane-wave calculation and fix $b=h/\Delta_0=0.73$. Assume a static standing wave $\Delta(z)=2d\Delta_0\cos(Qz)$, where $d$ is each harmonic's amplitude in units of the balanced gap. Set $u=v_F|Q|/(2\Delta_0)$. The trial fixes $d=0.22$ and $u=0.907$. Energies are relative to the normal state in units of $N_0\Delta_0^2$.

<!-- CLAIMS: C-002 -->
For a direction with absolute cosine $y$, set $k=2uy$ and choose the Bloch energy $\xi\in[-k/2,k/2)$. Particle and hole diagonals at index $n$ are $\xi+nk-b$ and $-\xi-nk-b$, respectively. The two harmonics connect opposite Nambu components at $n$ and $n+1$ with matrix element $d$. Alternating particle and hole sites form two tridiagonal matrices. Each edge has the centered shell condition $|\xi+(n+\tfrac12)k|\leq\omega_c/\Delta_0$. With one harmonic, the retained edges give independent pairs of sites (DS-B34).

<!-- CLAIMS: C-003 -->
Let $H_{\pm}$, $H_+$, $H_-$, and $H_0$ be the matrices with both, either, or neither harmonic. The two-harmonic interference is the integral $\int_0^1 dy\int_{-k/2}^{k/2}d\xi$ of the combined spectrum on the same site basis for all four matrices
$$
-\tfrac12\operatorname{Tr}(|H_{\pm}|-|H_+|-|H_-|+|H_0|),
$$
where the trace includes both chains and $|H|$ replaces each eigenvalue by its absolute value. The frequency calculation uses the identity $\int_0^\infty \log| (i\omega-a)/(i\omega-b)|\,d\omega=\pi(|a|-|b|)/2$ for real $a,b$. Add the resulting interference to the sum of the two independent single-wave energies at the same $d,u,b$. Wolfram evaluates the spectral expression directly for the finite-chain check (DS-B34).

<!-- CLAIMS: C-004 -->
At the physical shell cutoff of approximately $174.650777\Delta_0$, the two numerical grids give standing-wave energies $-0.0026688$ and $-0.0026806$. The optimized single plane wave in the earlier bounded search has energy $-0.000503074$ at the same mismatch. The fixed standing wave is lower in this benchmark. The difference between grids is approximately $1.2\times10^{-5}$. Standing-wave optimization, transition mismatches, and comparison with additional harmonics or wave directions remain NOT COMPUTED (DS-B33, DS-B35).
