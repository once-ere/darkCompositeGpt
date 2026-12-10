# Integrating the one-channel zeugon Boltzmann equation

## Evolution from equilibrium

<!-- CLAIMS: C-001 -->
Retain the charge-symmetric zeugon gas with only the tree reaction $Z^+Z^-\leftrightarrow A^3A^3$, visible radiation domination, conserved visible entropy, and constant temperature ratio $\xi_f=T'/T=0.5$. Here $T'$ and $T$ are dark and visible temperatures, $M=m_Z$ is the zeugon mass, and $x=M/T'$. Use $\alpha_d=0.1$ for the coupling and $g_*=g_{*s}=106.75$ for the visible energy and entropy counts. The yield $Y=n/s$ is the two-charge number density $n$ divided by visible entropy density $s$. Its equilibrium value is $Y_{\rm eq}=6(x/(2\pi))^{3/2}\exp(-x)\xi_f^3/(2\pi^2g_{*s}/45)$ at leading nonrelativistic order.

<!-- CLAIMS: C-002 -->
The earlier benchmark used $dY/dx=-\lambda(Y^2-Y_{\rm eq}^2)/x^2$ with $\lambda=\sqrt{\pi/45}(g_{*s}/\sqrt{g_*})(M_{\rm Pl}M/\xi_f)\sigma_{\rm eff}$, unreduced Planck mass $M_{\rm Pl}$, and $\sigma_{\rm eff}=19\pi\alpha_d^2/(9M^2)$. Set $u=1/(\lambda Y)$. Its equation is $du/dx=[1-(\lambda Y_{\rm eq}u)^2]/x^2$. Start at $u(x_i)=1/[\lambda Y_{\rm eq}(x_i)]$ and keep inverse production across the integration to the endpoint $x_e$. For $x\ge x_e$ drop the exponentially suppressed inverse term and use $u_\infty=u(x_e)+1/x_e$. This tail extrapolates the prescribed radiation-era scaling (DS-G34, DS-G35, DS-G41).

## Numerical comparison

<!-- CLAIMS: C-003 -->
Use the measured-density target $\Omega_Zh^2=0.120$, with $\Omega_Z$ the zeugon fraction of critical density and $h$ the reduced Hubble constant. Converting $Y_\infty=1/(\lambda u_\infty)$ by the same present visible entropy and critical density as in the earlier benchmark, both CVODE and IDA give $M\simeq8.75648\,{\rm TeV}$. With baseline endpoints $x_i=14$ and $x_e=100$, their mass roots agree within $10^{-6}\,{\rm TeV}$. Changing the endpoints to $x_i=12$ and $x_e=60$ and changing the tolerances leaves the density at the baseline mass within $2\times10^{-8}$ of $0.120$ in both implementations. The prescribed-match result with the same tree rate was about $8.86\,{\rm TeV}$ (DS-G36, DS-G41).

<!-- CLAIMS: C-004 -->
The solver includes inverse production while the gas leaves equilibrium. The Coulomb-enhanced Boltzmann evolution, dark-sector kinetic history, and additional reaction channels are NOT COMPUTED in this calculation.
