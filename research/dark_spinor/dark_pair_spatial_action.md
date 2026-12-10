# Spatial gradients in the projected pairing action

## Linearized shell

<!-- CLAIMS: C-001 -->
Use a zero-temperature, balanced, one-channel pairing shell with constant density of states $N_0$ and half-width $\omega_c$. Let $\xi$ be single-particle energy relative to the Fermi surface, $d>0$ the real stationary gap, and $E_\xi=\sqrt{\xi^2+d^2}$. Work in natural units. For an external momentum $\boldsymbol q$, take $\xi_\pm=\xi\pm\delta$ with $\delta=v_F|\boldsymbol q|\cos\vartheta/2$, Fermi speed $v_F=k_F/m_d$, dark fermion mass $m_d$, and angle $\vartheta$ between the shell direction and $\boldsymbol q$. Impose the cutoff on the common variable $\xi\in[-\omega_c,\omega_c]$. This choice linearizes the dispersion and uses a symmetric cutoff at finite momentum.

## Gradient coefficients

<!-- CLAIMS: C-002 -->
With $E_\pm=\sqrt{\xi_\pm^2+d^2}$, form the two Nambu Hamiltonians $h_\pm=\xi_\pm\tau_3-d\tau_1$ using Pauli matrices $\tau_i$ in the particle-hole basis. Use $\tau_1$ and $\tau_2$ for the real and imaginary fluctuations. For the static kernel, the two transition denominators give $2W_a/(E_++E_-)$, where
$$
2W_R=1+\frac{\xi_+\xi_--d^2}{E_+E_-},\qquad
2W_I=1+\frac{\xi_+\xi_-+d^2}{E_+E_-}.
$$
The mixed Nambu trace for opposite-energy projectors is odd in $\xi$ at fixed $\delta$, so the symmetric shell integral has no quadratic off-diagonal term from this bubble (DS-B08, DS-B17).

<!-- CLAIMS: C-003 -->
At fixed $\xi$ expand the two responses to second order in $\delta$. The radial response decreases by $5d^2\xi^2\delta^2/(2E_\xi^7)$ and the phase response decreases by $3d^2\delta^2/(2E_\xi^5)$. They enter the inverse kernels with a minus sign. Use the three-dimensional angular average $\langle\delta^2\rangle=v_F^2|\boldsymbol q|^2/12$ and integrate over the shell. Writing $s=\omega_c/\sqrt{\omega_c^2+d^2}$, the coefficients multiplying $|\boldsymbol q|^2$ are (DS-B17, DS-B18)
$$
Z_R^{(s)}=\frac{N_0 v_F^2}{12d^2}\left(\frac53 s^3-s^5\right),\qquad
Z_I^{(s)}=\frac{N_0 v_F^2}{4d^2}\left(s-\frac{s^3}{3}\right).
$$

## Quadratic action and phase speed

<!-- CLAIMS: C-004 -->
Write the complex field as $(d+\delta_R)e^{i\theta}$, where $\delta_R$ is the real amplitude fluctuation and $\theta$ is the angle. To first order the imaginary component is $d\theta$. Let $\tau$ denote Euclidean time and $\nabla$ the spatial gradient. For small frequency compared with $2d$ and $v_F|\boldsymbol q|\ll d$, the quadratic Euclidean Lagrangian is (DS-B09, DS-B10, DS-B18)
$$
\begin{aligned}
\mathcal L_{\rm E}^{(2)}
={}&\tfrac12 Z_R^{(t)}(\partial_\tau\delta_R)^2+
    \tfrac12 Z_R^{(s)}|\nabla\delta_R|^2+N_0s\,\delta_R^2\\
 &+\tfrac12 d^2Z_I^{(t)}(\partial_\tau\theta)^2+
    \tfrac12 d^2Z_I^{(s)}|\nabla\theta|^2,\\
Z_R^{(t)}={}&N_0s^3/(6d^2),\qquad Z_I^{(t)}=N_0s/(2d^2).
\end{aligned}
$$
Continue the squared Euclidean frequency $\nu^2$ to $-(\Omega+i0)^2$. The leading phase dispersion from the quadratic truncation is $\Omega=c_\theta|\boldsymbol q|$ with $c_\theta=v_F\sqrt{(1-s^2/3)/2}$. As $d/\omega_c$ tends to zero, $c_\theta/v_F$ tends to $1/\sqrt3$ (DS-B19).

<!-- CLAIMS: C-005 -->
For the illustrative massive-exchange benchmark with $d/\omega_c=0.005725711710$ and $v_F=0.2$, the three calculations give $d^2 Z_R^{(s)}/(N_0v_F^2)=0.055555555444$, $d^2 Z_I^{(s)}/(N_0v_F^2)=0.166666666599$, and $c_\theta=0.115471000189$. The graph varies $d/\omega_c$ while holding the linearized shell prescription fixed (DS-B05, DS-B18, DS-B19).

<!-- CLAIMS: C-006 -->
This stage supplies the spatial part of a reduced auxiliary-field action. Effects of band curvature, the finite-momentum cutoff prescription beyond the chosen common shell, gravitational perturbations, and the coupled gauge and pair dynamics are **NOT COMPUTED** here.
