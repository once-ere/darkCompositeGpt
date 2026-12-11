# SL2 neutral thermal onset and collective pole

## Finite-cutoff ordered phase

<!-- CLAIMS: C-001 -->
For SL2.3 use one Dirac adjoint species in a flat coframe, spin degeneracy two, color degeneracy $D=3$, fermion mass $m=1$, zero number chemical potential, and a sharp spatial momentum cutoff $\Lambda=4$. The parity-even four-fermion attraction is parameterized by a real pseudoscalar Hubbard–Stratonovich amplitude $P$ with additive term $P^2/(2G)$. Set $E_p=\sqrt{p^2+m^2+P^2}$, with $p$ the magnitude of three-momentum. Choose $G=1.2G_{c,0}$, where
$$
G_{c,0}^{-1}=2D\int_0^\Lambda\frac{p^2\,dp}{2\pi^2\sqrt{p^2+m^2}} .
$$
The thermal negative- and positive-energy occupations give the finite-temperature stationarity equation (DS-B82)
$$
P\left[\frac1G-2D\int_0^\Lambda\frac{p^2\,dp}{2\pi^2 E_p}
                  \tanh\!\left(\frac{E_p}{2T}\right)\right]=0 .
$$

<!-- CLAIMS: C-002 -->
At fixed $T>0$, $\tanh(E_p/(2T))/E_p$ decreases with $E_p$. For $x>0$ the function $\tanh x-x\operatorname{sech}^2 x$ is positive because it starts at zero and its derivative is $2x\operatorname{sech}^2x\tanh x>0$. The kernel also decreases with temperature. Thus a unique positive amplitude and its parity partner exist below the critical temperature, determined by the bracket at $P=0$. Rust and Wolfram give $T_c\simeq1.136904781$ in the model units. At $T/T_c=0.95$ the amplitude is about $0.728550155$, and at $T/T_c=0.999$ it is about $0.105644585$. The ordered amplitude tends to zero at the equilibrium transition (DS-B82).

## Pole and pair continuum

<!-- CLAIMS: C-003 -->
Let $\eta=\operatorname{diag}(1,-1,-1,-1)$ and let the Dirac matrices satisfy $\{\gamma^a,\gamma^b\}=2\eta^{ab}I_4$, with $I_4$ the $4\times4$ identity. Put $\gamma^5=i\gamma^0\gamma^1\gamma^2\gamma^3$ and $\Gamma_P=i\gamma^0\gamma^5$. Let $p_i$, for $1\le i\le3$, denote the Cartesian momentum components. The one-particle Hamiltonian is $H=\sum_{i=1}^3\gamma^0\gamma^i p_i+\gamma^0m+\Gamma_P P$. If $Q_\pm=(I_4\pm H/E_p)/2$ are the projectors onto the energies $\pm E_p$, the vertex trace between the two energy subspaces at zero spatial momentum transfer is $\operatorname{tr}(Q_-\Gamma_P Q_+\Gamma_P)=2(1-P^2/E_p^2)$. In the collisionless quadratic response of the same Hubbard–Stratonovich theory, the inverse retarded response at zero spatial momentum and nonzero frequency $\omega$ is (DS-B82)
$$
\mathcal D_P^{-1}(\omega)=\frac1G-
2D\int_0^\Lambda\frac{p^2\,dp}{2\pi^2 E_p}
\tanh\!\left(\frac{E_p}{2T}\right)
\frac{4(E_p^2-P^2)}{4E_p^2-(\omega+i0)^2}.
$$

<!-- CLAIMS: C-004 -->
For the ordered saddle substitute its gap equation. The result factorizes (DS-B82)
$$
\mathcal D_P^{-1}(\omega)=[4P^2-(\omega+i0)^2]\,
2D\int_0^\Lambda\frac{p^2\,dp\ \tanh(E_p/(2T))}
 {2\pi^2 E_p[4E_p^2-(\omega+i0)^2]} .
$$
For real frequencies $|\omega|<2\sqrt{m^2+P^2}$ the integral is positive, so a simple pole lies at $\omega_P=2|P|$. The threshold is $2\sqrt{m^2+P^2}$, which is strictly higher at $m>0$. At $T=0$ the two values are $\omega_P\simeq3.58592754$ and $2\sqrt{m^2+P^2}\simeq4.10595620$. Finite-temperature intraband contributions at exactly zero frequency can enter the thermodynamic derivative. The displayed retarded response is the zero-spatial-momentum interband response continued at nonzero frequency. Scattering widths, finite-momentum poles and additional interaction channels are NOT COMPUTED (DS-B82).

## Cooling benchmark

<!-- CLAIMS: C-005 -->
On a prescribed radiation background with initial scale factor one, initial Hubble parameter $H_i=0.01$, and dark temperature $T_i=2$ in the model units, take $a_{\rm rad}(t)=\sqrt{1+2H_i t}$ and $T(t)=T_i/a_{\rm rad}(t)$. Here $t$ is time elapsed since the initial condition. The equilibrium criterion is crossed at $a_{\rm rad}=T_i/T_c\simeq1.759162273$ and $t\simeq104.732595$. This cooling check assumes entropy conservation with constant relativistic degrees of freedom and no feedback on the prescribed radiation background. The equilibrium criterion leaves the nucleation, real-time approach to the condensate, relic abundance and absolute vacuum density NOT COMPUTED (DS-B82).
