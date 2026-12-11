# Coulomb-enhanced zeugon Boltzmann integration

<!-- CLAIMS: C-001 -->
Use the same symmetric zeugon gas and one annihilation channel $Z^+Z^-\leftrightarrow A^3A^3$ as in the tree-level Boltzmann calculation. Take constant $T'/T=0.5$, visible radiation domination, visible entropy conservation, visible counts $g_*=g_{*s}=106.75$, and coupling $\alpha_d=0.1$. Here $T'$ and $T$ are dark and visible bath temperatures. Assume a thermal $A^3$ bath at $T'$ and that the zeugons remain in kinetic equilibrium with it, so the zeugon speed distribution is Maxwellian at $T'$ even after chemical departure.

## Evolution with inverse production

<!-- CLAIMS: C-002 -->
Let $x=M/T'$ for zeugon mass $M=m_Z$, let $Y$ be the total yield of both charged states per unit visible entropy, and write $Y_{\rm eq}$ for its equilibrium value. Define $u=1/(\lambda Y)$ using the dimensionless tree-rate coefficient $\lambda$ of the preceding Boltzmann calculation. The vacuum Coulomb-modified coefficient multiplies both forward and inverse processes under detailed balance. The thermal average $\overline S(x)$ of the dimensionless Coulomb enhancement at zero separation gives $du/dx=\overline S(x)[1-(\lambda Y_{\rm eq}u)^2]/x^2$. Start at equilibrium at $x_i$. Integrate to $x_e$, then use $u_\infty=u(x_e)+\int_{x_e}^\infty dx\,\overline S(x)/x^2$ with inverse production dropped there. This tail still assumes radiation-era scaling and kinetic equilibrium (DS-G38, DS-G39, DS-G41, DS-G50).

## Result and limitations

<!-- CLAIMS: C-003 -->
CVODE and IDA give $M\simeq17.09944\,{\rm TeV}$ for the target density $\Omega_Z h^2=0.120$, where $\Omega_Z$ is the zeugon density in units of critical density and $h$ is the reduced Hubble constant. The default interval is $x_i=14$ to $x_e=100$. Repeating at the fitted mass with interval $12$ to $60$ and changed tolerances gives a density within $2\times10^{-8}$ of the target in both solvers. The two fitted roots differ by less than $5\times10^{-7}\,{\rm TeV}$. The earlier prescribed matching calculation with Coulomb enhancement gave $17.23\,{\rm TeV}$. The unenhanced Boltzmann calculation gave $8.75648\,{\rm TeV}$ (DS-G39, DS-G41, DS-G50).

<!-- CLAIMS: C-004 -->
The numerical agreement checks the integration under a fixed background. The dark-sector temperature history, plasma screening, loss of kinetic equilibrium, radiative capture, other channels, and observed structure are NOT COMPUTED here.
