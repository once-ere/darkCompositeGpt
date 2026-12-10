# Static pairing and homogeneous time response

## Pairing assumptions

<!-- CLAIMS: C-001 -->
Use the projected massive-vector shell with constant attraction $G_s>0$, half-width $\omega_c$, and constant density of states $N_0$. The two branch masses and occupations coincide. The internal channel and spin-singlet projection are fixed and the calculation is at zero temperature. The projected strength is $G_s=4\pi\alpha_d\log(1+4k_F^2/m_Z^2)/(3k_F^2)$, with $\alpha_d$ the dark fine-structure constant, $k_F$ the Fermi momentum and $m_Z$ the vector mass. The benchmark takes $\alpha_d=0.1$, $k_F=m_Z$, dark fermion mass $m_d=5m_Z$, $\omega_c=0.02m_Z$, and $N_0=m_dk_F/(2\pi^2)$ for one paired branch (DS-B04, DS-B05). Here $\lambda=N_0G_s$. The pair operator $P$ annihilates one pair in the chosen channel. A real source $J$ enters the reference Hamiltonian as $-J(P+P^\dagger)$.

## Three static representations of the shell

<!-- CLAIMS: C-002 -->
Set $x=J/\omega_c>0$ and define $f=\langle P\rangle/(N_0\omega_c)$ for real expectation. In units of $N_0\omega_c^2$, the quadratic reference energy relative to $J=0$ is
$$
w(x)=-\left(\sqrt{1+x^2}-1+x^2\operatorname{arsinh}(1/x)\right).
$$
Its derivative is $w'(x)=-2f(x)$ with $f(x)=x\operatorname{arsinh}(1/x)$. The factor of two comes from the two source insertions $P$ and $P^\dagger$ (DS-B06).

<!-- CLAIMS: C-003 -->
In the Hubbard–Stratonovich representation the Gaussian term supplies $x^2/\lambda$, so the static potential is $V_{\rm HS}(x)=w(x)+x^2/\lambda$. In the pair-expectation representation define the Legendre transform $k(f)=w(x)+2xf$ with $k'(f)=2x$ and take $V_{\rm pair}(f)=k(f)-\lambda f^2$. This is a Legendre calculation for a spatially constant, equal-time anomalous expectation. A bilocal Cornwall–Jackiw–Tomboulis action and its self-consistent stationarity equations are **NOT COMPUTED** (DS-B06).

<!-- CLAIMS: C-004 -->
For a Kohn–Sham-like static construction in the same shell, take the quadratic Bogoliubov–de Gennes reference with one-body matrix $h_\xi=\xi\tau_3-J_{\rm KS}\tau_1$, where $\xi$ is energy relative to the Fermi surface and $\tau_i$ are Nambu Pauli matrices. Choose $-\lambda f^2$ as the anomalous interaction functional. Its derivative fixes $J_{\rm KS}=\omega_c\lambda f$. This construction uses the same restricted functional and feedback as the Legendre calculation. A microscopic anomalous density functional is **NOT COMPUTED** (DS-B06).

<!-- CLAIMS: C-005 -->
All three stationarity conditions give $x=\lambda f(x)$. On the reference relation $f=f(x)$, $V_{\rm HS}-V_{\rm pair}=(x-\lambda f)^2/\lambda$. The potentials coincide at the paired stationary point. The curvatures in their own variables are $2/\lambda-2f'(x)$ and $2/f'(x)-2\lambda$, where $f'(x)=\operatorname{arsinh}(1/x)-1/\sqrt{1+x^2}$. At the benchmark they give a positive radial curvature, with $V_{\rm HS}''=1.999967217031$. The stationary values are $x=0.005725711710$, $f=0.033529445975$, and $V_{\rm HS}=V_{\rm pair}=-0.000016391753$ (DS-B06, DS-B07).

## Homogeneous effective action

<!-- CLAIMS: C-006 -->
Let $\Delta_0$ be the complex auxiliary pairing field at its stationary point. Choose its constant phase so that $d=|\Delta_0|=\omega_c x>0$ at the paired saddle. Write $E_\xi=\sqrt{\xi^2+d^2}$ and $h_\xi=\xi\tau_3-d\tau_1$. The two projectors $P_\pm=(1\pm h_\xi/E_\xi)/2$ define interband weights $W_R=\operatorname{tr}(P_-\tau_1P_+\tau_1)=\xi^2/E_\xi^2$ and $W_I=\operatorname{tr}(P_-\tau_2P_+\tau_2)=1$. The cross trace is odd in $\xi$ and integrates to zero on the symmetric shell (DS-B08).

<!-- CLAIMS: C-007 -->
The two spectral denominators for the spacing $2E_\xi$ give the response $-4E_\xi W_a/(4E_\xi^2+\omega^2)$ at Euclidean frequency $\omega$. Adding the Gaussian term gives
$$
K_a(i\omega)=\frac{2}{G_s}
-N_0\int_{-\omega_c}^{\omega_c}
 \frac{4E_\xi W_a}{4E_\xi^2+\omega^2}\,d\xi ,
\qquad a=R,I.
$$
With $s=\omega_c/\sqrt{\omega_c^2+d^2}$ the gap equation gives $K_R(0)=2N_0s$ and $K_I(0)=0$ (DS-B09).

<!-- CLAIMS: C-008 -->
Expanding for $|\omega|\ll 2d$ gives $K_a(i\omega)=K_a(0)+Z_a\omega^2+O(\omega^4)$ and $Z_a=(N_0/4)\int_{-\omega_c}^{\omega_c}W_a/E_\xi^3\,d\xi$. The resulting coefficients are $Z_R=N_0s^3/(6d^2)$ and $Z_I=N_0s/(2d^2)$. At the benchmark $d^2Z_R/N_0=0.166658471059$ and $d^2Z_I/N_0=0.499991804258$ (DS-B10).

<!-- CLAIMS: C-009 -->
For a small phase $\theta$ in $\Delta=(d+\delta_R)e^{i\theta}$, the imaginary fluctuation is $d\theta$ at linear order. The homogeneous Euclidean quadratic Lagrangian to second order in time derivatives is
$$
\mathcal L_{\rm E}^{(2)}=
\tfrac12 Z_R(\partial_\tau\delta_R)^2
+\tfrac12 d^2Z_I(\partial_\tau\theta)^2
+\tfrac12 K_R(0)\delta_R^2 .
$$
The time-derivative truncation assumes frequencies much smaller than the two-quasiparticle threshold $2d$. The real-time pole spectrum and the finite-momentum kinetic terms are **NOT COMPUTED** here (DS-B09, DS-B10).
