# A Pauli vertex correction with a positive transverse spectral input

## The projected calculation

<!-- CLAIMS: C-001 -->
Use the flat Abelian current of the projected torsion saddle. Let $N$ be the number of Dirac components, $m>0$ the fermion gap held fixed in the internal propagators, and $c>0$ the zero-transfer coefficient of the transverse gauge inverse per component. Use the covariance $P_T^+(k^2)/N$ from DS-B99q as a prescribed scalar coefficient of the Euclidean transverse projector $\delta_{\alpha\beta}-k_\alpha k_\beta/k^2$. The spectral representation is $P_T^+(k^2)=\int_{[0,\infty)}(k^2+\nu)^{-1}\,d\mu(\nu)$, where $\nu$ is mass squared. The positive measure $d\mu$ has a mass $1/c$ at zero and density $\varrho_T(\nu)$ above $4m^2$. Its total mass is $-r_T$, with $r_T<0$ the residue of the removed Euclidean pole (DS-B99q, DS-B99r).

<!-- CLAIMS: C-002 -->
For the vertex use Minkowski signature $(+,-,-,-)$ after continuation. The incoming and outgoing fermion momenta $p,p'$ obey $p^2={p'}^2=m^2$, $q=p'-p$ and $s=-q^2\ge0$. The Pauli form factor $F_2(-s)$ is the coefficient of $i\sigma^{\mu\nu}q_\nu/(2m)$ between on-shell spinors, with $\sigma^{\mu\nu}=i[\gamma^\mu,\gamma^\nu]/2$ and $\gamma^\mu$ the Minkowski Dirac matrices. The external unit charge is stripped off; the exchange contribution carries the explicit factor $1/N$ from the covariance (DS-B99l, DS-B99r).

<!-- CLAIMS: C-003 -->
For the Pauli term we can use just the metric part of the internal tensor. Indeed, define $\widehat S(\ell)=(\slashed \ell-m)^{-1}$ with overall Feynman factors suppressed and $\slashed\ell=\sum_\mu\gamma^\mu\ell_\mu$. On the two ends of the internal photon the momentum contractions obey $\overline U(p')\slashed k\,\widehat S(p'-k)=-\overline U(p')$ and $\widehat S(p-k)\slashed k\,U(p)=-U(p)$ by the on-shell Dirac equations. Consequently the $k_\alpha k_\beta/k^2$ term cancels both internal fermion inverses and leaves a multiple of the Dirac structure $\overline U(p')\gamma^\mu U(p)$, with zero Pauli coefficient. The argument can be used before taking regulator limits in the individual loop terms (DS-B99l, DS-B99r).

## Quadrature at all spacelike transfers

<!-- CLAIMS: C-004 -->
At a fixed spectral mass squared $\nu$, use the one-loop Pauli projection of DS-B99l. For fermion parameters $x,y$ in the Feynman triangle, set $u=x+y$ and $t=x/(x+y)$, so $dx\,dy=u\,du\,dt$. The triangle denominator becomes $u^2[m^2+s t(1-t)]+\nu(1-u)$. Inserting the spectral measure gives (DS-B99l, DS-B99q, DS-B99r).

<!-- CLAIMS: C-005 -->
$$
 N F_2(-s)
 =\frac{m^2}{4\pi^2}\int_{[0,\infty)}d\mu(\nu)
   \int_0^1 (1-u)J_{m^2+\nu(1-u)/u^2}(s)\,du ,
 \qquad
 J_\eta(s)=\int_0^1\frac{dt}{\eta+s t(1-t)} .
$$

<!-- CLAIMS: C-006 -->
Since $\eta\ge m^2$, the integrand of the $t$ representation is bounded by $(1-u)/m^2$. The finite spectral mass then gives a bound independent of $s\ge0$ and of a nonnegative added photon mass squared. The Pauli projection is ultraviolet finite at each mass by DS-B99l. Apply dominated convergence to the already finite Pauli projections. Keep the massless atom in $d\mu$, add the common regulator mass squared to every photon propagator, and let it tend to zero while extending the upper limit of the spectral mass integral. For the parameter average, $J_\eta(0)=1/\eta$, and its exact expression for $s>0$ is $4\operatorname{arsinh}(\sqrt{s/(4\eta)})/(\sqrt{s}\sqrt{s+4\eta})$ (DS-B99l, DS-B99q, DS-B99r).

<!-- CLAIMS: C-007 -->
The result is positive at every finite $s$ and decreases strictly with $s$, since each integrand decreases except on the zero-measure parameter endpoints. At fixed $\eta$, $sJ_\eta(s)/\log(s/m^2)\to2$. This ratio is bounded by its value with $\eta=m^2$, which is uniformly bounded for sufficiently large $s$. Applying dominated convergence again gives $N F_2(-s)\sim m^2(-r_T)\log(s/m^2)/(4\pi^2 s)$ at large transfer (DS-B99r).

## Benchmarks

<!-- CLAIMS: C-008 -->
For $m^2=1/4$ and $c=0.01$ in the reference units, the total spectral mass is about $172.89109318$. The values of $N F_2(-s)$ at $s=0,1,4,16$ are approximately $1.27922664$, $0.80077503$, $0.41824939$, and $0.16730071$. At $s=4$ the massless and continuous contributions are approximately $0.40883947$ and $0.00940992$. Rust compactifies the logarithmic spectral mass and uses fixed Gaussian rules at two resolutions. Wolfram performs adaptive two-dimensional quadrature up to logarithmic mass $40$. The omitted tail therein is bounded using $(1-u)J_\eta(s)\le u^2/\nu$, the finite spectral mass, and $\nu\ge 4m^2 e^{40}$ on that tail (DS-B99q, DS-B99r).

<!-- CLAIMS: C-009 -->
![The massless and continuous parts of the first Pauli correction across spacelike transfers (DS-B99r).](sl2_spectral_pauli_vertex_figure.pdf)

<!-- CLAIMS: C-010 -->
The prescription produces a nonzero on-shell transverse vertex correction using the positive, pole-subtracted covariance as an input. Its internal fermion mass and its screening input are fixed. The off-shell transverse tensor, its feedback on the momentum-dependent gap and polarization, and a common action deriving the spectral prescription are separate unresolved parts of the microscopic problem (DS-B99q, DS-B99r).
