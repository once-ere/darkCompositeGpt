# Vacuum bounds for the static dark exchange kernel

## Massive zeugon exchange alone

<!-- CLAIMS: C-001 -->
Use the reduced nonrelativistic two-body Hamiltonian for equal dark masses $m_d$, with reduced mass $\mu=m_d/2$ and relative coordinate of radius $r$. Write $\alpha_d=g_d^2/(4\pi)$ for compact coupling and $m_Z$ for the zeugon mass. In the neutral basis $\lvert P\rangle=(\lvert11\rangle+\lvert22\rangle)/\sqrt2$ and $\lvert N\rangle=\lvert33\rangle$, the massive exchange has off-diagonal entries $-\sqrt2\,\alpha_d e^{-m_Zr}/r$ and zero diagonals. Its attractive eigenchannel has potential $V_Y=-\sqrt2\,\alpha_de^{-m_Zr}/r$ (DS-G12).

<!-- CLAIMS: C-002 -->
For each orbital angular momentum $\ell\ge0$, the reduced radial wavefunction $u(r)$ vanishes at zero. It obeys $|u(r)|^2\le r\int_0^\infty |u'(s)|^2ds$ by writing $u(r)=\int_0^r u'(s)ds$ and using Cauchy–Schwarz. Thus
$$
\int_0^\infty |V_Y(r)||u(r)|^2dr\le
\frac{\sqrt2\alpha_d}{m_Z}\int_0^\infty |u'(r)|^2dr .
$$
The derivative kinetic term has coefficient $1/(2\mu)$ and the centrifugal term is nonnegative. Therefore $2\sqrt2\mu\alpha_d/m_Z<1$ excludes negative energy in every massive-only radial channel, including the repulsive eigenchannel. This sufficient exclusion follows from the same potential moment used in standard central-field bounds. At $\alpha_d=0.1$ and $m_d=5m_Z$ it gives $0.707106781187<1$ (DS-B26). [Bargmann, 1952](https://doi.org/10.1073/pnas.38.11.961).

## Restoring the residual massless interaction

<!-- CLAIMS: C-003 -->
The residual term is diagonal with $-\alpha_d/r$ in $\lvert P\rangle$ and zero in $\lvert N\rangle$. Use a normalized trial vector entirely in $\lvert P\rangle$ and radial shape $u(r)\propto r^{\ell+1}e^{-\beta r}$ with $\beta>0$. Its massive-exchange expectation vanishes because the massive matrix is off diagonal. In the Coulomb term $\langle1/r\rangle=\beta/(\ell+1)$, and the radial plus angular kinetic expectation is $\beta^2/(2\mu)$. These follow by integrating powers of $r$ against $e^{-2\beta r}$. Minimizing in $\beta$ gives $\beta=\mu\alpha_d/(\ell+1)$ and
$$
E_{\ell,\inf}\le-\frac{\mu\alpha_d^2}{2(\ell+1)^2}.
$$
The static continuum threshold is zero. The negative variational value implies at least one bound state in each considered angular sector of this coupled potential. For the same benchmark, $E_{0,\inf}/m_Z\le-0.0125$ and $E_{1,\inf}/m_Z\le-0.003125$. These are upper bounds on energies, with $\ell=0$ and $\ell=1$ the S and P waves respectively (DS-B27).

<!-- CLAIMS: C-004 -->
The massive-only result concerns the vacuum radial Hamiltonian. A Fermi surface can still support a gap in a prescribed attractive shell, as in the separate finite-density calculation. The full static vacuum bound uses the residual Coulomb term in its trial state. The actual bound-state masses and widths, vacuum flavor structure beyond this model, and microscopic cosmological populations are **NOT COMPUTED** here (DS-B05, DS-B26, DS-B27).
