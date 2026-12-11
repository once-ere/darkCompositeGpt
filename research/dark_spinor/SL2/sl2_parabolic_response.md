# An absolute screened-response reference for the parabolic paired band

## The reference model and contact normalization

<!-- CLAIMS: C-001 -->
Use a flat Euclidean model at zero temperature. The two particle–hole components carry the same Abelian charge, normalized to one. A particle of charge $+1$ and a hole of a species of charge $-1$ both have charge $+1$. Here $\mathbf p$ is the spatial momentum, $p_0$ is the Euclidean frequency, $m$ is the mass, and $k_F$ is the reference Fermi momentum. The dispersion is $\xi(\mathbf p)=(|\mathbf p|^2-k_F^2)/(2m)$. With a positive constant gap $\Delta$, the inverse propagator is $i p_0 I_2-\xi\tau_3-\Delta\tau_1$, where $I_2$ is identity, $\tau_3=\operatorname{diag}(1,-1)$ and $\tau_1$ exchanges the two components. The excitation energy is $E(\mathbf p)=\sqrt{\xi(\mathbf p)^2+\Delta^2}$. Use the complete parabolic band in the loop. There is no pairing-shell cutoff in this reference response (DS-B99c, DS-B99f).

<!-- CLAIMS: C-002 -->
For the spatial two-probe contact, subtract the empty-state contribution. An empty-state subtraction means that a momentum mode with zero occupation carries no diamagnetic contact. The resulting occupation in this two-component convention is $1-\xi/E$. The contact for one spatial direction is $\int(1-\xi/E)\,d^3\mathbf p/[(2\pi)^3m]$. Integrating the derivative of $(p_j/m)(1-\xi/E)$ over momentum gives the equivalent expression

<!-- CLAIMS: C-003 -->
$$
 K_{\rm dia}=\int_{\mathbb R^3}\frac{d^3\mathbf p}{(2\pi)^3}\left(\frac{p_j}{m}\right)^2\frac{\Delta^2}{E(\mathbf p)^3}.
$$

<!-- CLAIMS: C-004 -->
The surface term vanishes because $1-\xi/E=O(|\mathbf p|^{-4})$ at large momentum. This normalization matches the derivative of the quadratic band. It fixes the absolute spatial contact that was distinct from the earlier finite polarization difference (DS-B99e, DS-B99f).

## Density and current at general transfers

<!-- CLAIMS: C-005 -->
Let $\eta$ be the Euclidean transfer frequency and $q=|\mathbf q|$ the magnitude of the spatial transfer. Write $\xi_\pm=\xi(\mathbf p\pm\mathbf q/2)$, $E_\pm=\sqrt{\xi_\pm^2+\Delta^2}$ and $S=E_++E_-$. In the frequency integral each propagator is a sum over energies $\pm E_\pm$. At momentum side $t=\pm$, the projector onto excitation energy $\sigma E_t$ for $\sigma=\pm1$ is $(I_2+\sigma(\xi_t\tau_3+\Delta\tau_1)/E_t)/2$. At zero temperature only terms connecting an occupied negative energy to an empty positive energy contribute. The two interband denominators sum to $2S/(\eta^2+S^2)$. Each projector trace carries a factor $1/2$, so the scalar response formulas below use $S/(\eta^2+S^2)$. Define

<!-- CLAIMS: C-006 -->
$$
 d=1-\frac{\xi_+\xi_-+\Delta^2}{E_+E_-},\qquad
 d_J=1-\frac{\xi_+\xi_--\Delta^2}{E_+E_-}.
$$

<!-- CLAIMS: C-007 -->
The density insertion is proportional to $I_2$, giving $d$. Conjugation by the current's factor $\tau_3$ reverses the sign of the $\tau_1$ component, giving $d_J$. With the Euclidean density insertion $iI_2$, the charge-one polarization coefficients are

<!-- CLAIMS: C-008 -->
$$
 \chi=\int\frac{d^3\mathbf p}{(2\pi)^3}\frac{S d}{\eta^2+S^2},\qquad
 K_j=\int\frac{d^3\mathbf p}{(2\pi)^3}\left(\frac{p_j}{m}\right)^2
      \left[\frac{\Delta^2}{E^3}-\frac{S d_J}{\eta^2+S^2}\right].
$$

<!-- CLAIMS: C-009 -->
With direction $j$ parallel to $\mathbf q$ the coefficient is $K_L$, and with direction $j$ perpendicular to $\mathbf q$ it is $K_T$ for one transverse polarization. The azimuthal average replaces $p_j^2$ by $|\mathbf p|^2x^2$ for $K_L$ and $|\mathbf p|^2(1-x^2)/2$ for $K_T$, where $x$ is the cosine between $\mathbf p$ and $\mathbf q$. The gap is real and positive, so the denominators are regular at finite real Euclidean momentum. The spatial terms are each $O(|\mathbf p|^{-4})$ after the velocity factor, hence integrable in three dimensions. The density integrand also decays integrably. The formulas extend to all finite Euclidean transfers, including the static limit (DS-B93, DS-B99f).

<!-- CLAIMS: C-010 -->
The background gauge symmetry requires transversality of the full Euclidean polarization tensor. One consequence, the Ward relation for its longitudinal component, is $q^2K_L=\eta^2\chi$. In the bubble this follows by contracting the single vertex with $Q=(\eta,\mathbf q)$, which replaces it by the difference of inverse propagators at the two momenta. After the spectral frequency integration and the empty-state subtraction, shifting the convergent loop terms cancels the two-probe contact. The empty-state subtraction and the matched spatial contact are used in this identity. At $\eta=q=0$ the two spatial terms in the displayed integrand cancel and $d=0$ (DS-B99c, DS-B99f).

## Executed reference values

<!-- CLAIMS: C-011 -->
Set $m=3$, $k_F=2$ and $\Delta=0.03$. The matched contact is approximately $0.09045173$. At $\eta=0.08$, $q=0.45$, the charge-one density, longitudinal and transverse coefficients are approximately $0.31934193$, $0.01009278$ and $0.02610973$. Rust integrates the whole radial half-line, including a mapped infinite tail. Wolfram independently integrates the response with a separate radial map and checks the contact. The check covers the absolute reference that can be combined with a polarization difference at the same mass, Fermi momentum, charge and reference gap. This is the response of a specified quadratic paired band. It does not fix an irreducible many-body vertex, meaning the part of a vertex equation that generates further dressing when iterated (DS-B99e, DS-B99f).

<!-- CLAIMS: C-012 -->
![Absolute reference response of the parabolic paired band at several transfers.](sl2_parabolic_response_figure.pdf)
