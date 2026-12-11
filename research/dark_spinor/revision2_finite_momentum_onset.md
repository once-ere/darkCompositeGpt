# Revision 2 finite-momentum instability of the normal state

## Projected shell and linear response

<!-- CLAIMS: C-001 -->
Consider the mixed pair of two dark Dirac species of opposite intrinsic parity at zero temperature. The balanced interaction has positive strength $G$ and one-branch density of states $N_0$. Use the dimensionless coupling $\lambda=N_0G$, a symmetric shell of half-width $\omega_c$, and fixed mean chemical potential. The half-difference of the chemical potentials is $h>0$, the Fermi speed is $v_F$, and $q$ is the magnitude of total pair momentum. Linearize the single-particle energies around the common Fermi surface. Define $y$ as the cosine between relative and total momenta and $\delta_y=h-v_F q y/2$.

<!-- CLAIMS: C-002 -->
At fixed direction, the two normal energies in the pair are $\xi\pm\delta_y$, where $\xi$ is the radial energy relative to the mean chemical potential. The zero-temperature pair susceptibility contains the factor $[1-n_F(\xi+\delta_y)-n_F(\xi-\delta_y)]/(2\xi)$, with $n_F$ the zero-temperature occupancy. It is $1/(2|\xi|)$ outside the blocked interval $|\xi|<|\delta_y|$. For $h(1+z)<\omega_c$, with $z=v_Fq/(2h)$, the radial integral and angular average give the instability equation
$$
\frac{1}{\lambda}=\log\!\left(\frac{\omega_c}{h}\right)-\Phi(z),\qquad
\Phi(z)=\frac12\int_{-1}^{1}\log|1-zy|\,dy.
$$
The logarithmic zero inside the angular integral is integrable. The equation locates the zero of the quadratic coefficient for a finite-momentum pairing field about the normal state (DS-B30, DS-B31).

## Maximizing the instability mismatch

<!-- CLAIMS: C-003 -->
The angular function is $\Phi(z)=[(1+z)\log(1+z)-(1-z)\log|1-z|]/(2z)-1$ for $z>0$, with the continuous values at $z=0,1$. Its derivative for $z\ne 0,1$ is $[2z-\log((1+z)/|1-z|)]/(2z^2)$. It decreases on $0<z<1$. For $z>1$ the log decreases from infinity as $2z$ increases, so the unique minimum solves $\log[(z+1)/(z-1)]=2z$. It gives $z_*=1.199678640258$ and $\Phi(z_*)=-0.411367363173$ (DS-B30).

<!-- CLAIMS: C-004 -->
Within the unclipped shell regime the maximum normal instability mismatch is $h_*=\omega_c\exp[-1/\lambda-\Phi(z_*)]$. For the benchmark $1/\lambda=3\pi/\log 5$, the balanced gap $\Delta_0=\omega_c\,\operatorname{csch}(1/\lambda)$ and $h_*/\Delta_0=0.754433597525$. With $v_F=0.2$ and $\omega_c/m_Z=0.02$, where $m_Z$ is the zeugon mass, $q_*/m_Z=0.001036442995$. The uniform thermodynamic crossing is $h/\Delta_0=0.707103883524$ in the same cutoff convention. The figure plots both scales. The finite-momentum result is the loss of local normal-state stability. Selection and thermodynamic competition of finite-amplitude configurations remain NOT COMPUTED here (DS-B28, DS-B31).
