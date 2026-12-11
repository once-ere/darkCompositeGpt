# Revision 3 neutral contact vacuum with a proper-time cutoff

<!-- CLAIMS: C-001 -->
Assume the same zero-density neutral pseudoscalar contact truncation, with three compact components, a bare Dirac mass $m_d>0$ and a real uniform source $s$. Use a proper-time cutoff $\Lambda^{-2}$ on the Euclidean determinant. The regulated constant-field calculation is invariant under Euclidean four-dimensional rotations. The contact coupling is $G_P$ with mass dimension $-2$. Below use $\sigma=s/\Lambda$, $m=m_d/\Lambda$, $g=G_P\Lambda^2$ and $v=[V(s)-V(0)]/\Lambda^4$.

<!-- CLAIMS: C-002 -->
The fermion-loop contribution per Dirac field is minus twice the momentum integral of $\log[(p_E^2+m_d^2+s^2)/(p_E^2+m_d^2)]$, where $p_E$ is the Euclidean four-momentum. The Gaussian momentum integral at proper time $t$ is $(16\pi^2t^2)^{-1}$. With $x=t\Lambda^2$ and $J_n(a)=\int_1^\infty x^{-n}e^{-ax}dx$, the resulting subtracted potential is
$$
v(\sigma)=\frac{\sigma^2}{2g}
+\frac{3}{8\pi^2}[J_3(m^2+\sigma^2)-J_3(m^2)].
$$
Differentiation gives $v'(\sigma)=\sigma[1/g-(3/4\pi^2)J_2(m^2+\sigma^2)]$. The bracket increases with $\sigma^2$. The critical coupling is $g_c=4\pi^2/[3J_2(m^2)]$ and, above threshold, the nonzero stationary points are a pair of degenerate minima (DS-G68).

<!-- CLAIMS: C-003 -->
At $m=0.1$ the critical coupling is $13.85688195$. At $g=1.25g_c$, the minima have $|\sigma|=0.265716426$ and dimensionless curvature $v''=0.021675875$. The difference in vacuum energy is $v=-0.000227047622$. The plot in `figures/neutral_proper_time_curve.pdf` shows the change in shape between $0.95g_c$ and $1.25g_c$. The proper-time and sharp spatial regulators use different definitions of the cutoff and bare coupling. A matching prescription between them remains NOT COMPUTED (DS-G56, DS-G57, DS-G68, DS-G69).

<!-- CLAIMS: C-004 -->
In a flat constant Lorentzian metric of signature $(+---)$ the subtracted vacuum term has action $-\int d^4x\sqrt{-\det g_{\mu\nu}}\,\Delta V$, with $\Delta V=\Lambda^4 v$. With $T_{\mu\nu}=2(\sqrt{-\det g_{\alpha\beta}})^{-1}\delta S_{\rm matter}/\delta g^{\mu\nu}$, its stress difference is $\Delta V\,g_{\mu\nu}$. At the nonzero minima, in an orthonormal rest frame, $\Delta\rho=\Delta V<0$ and $\Delta p=-\Delta V>0$. The subtraction fixes only the difference at the same metric. An absolute renormalized vacuum energy, curvature-dependent terms of the stress and cosmological acceleration from the full microscopic sector remain NOT COMPUTED (DS-G69).
