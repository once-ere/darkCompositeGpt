# A frequency-resolved SL2.2 gap with continuous transfer feedback

## The gap map

<!-- CLAIMS: C-001 -->
Use a flat zero-temperature system with common fermion mass $m=3$, Fermi momentum $k_F=2$, and opposite charges of magnitude $g=0.4$. Define $D=mk_F/(2\pi^2)$, $v=k_F/m$, and the energy shell $|\xi|<\Omega=0.1$. The incoming momentum magnitude is $p=\sqrt{k_F^2+2m\xi}$ and the outgoing momentum magnitude is fixed to $k_F$. With incoming Euclidean frequency $\nu$ and outgoing frequency $\omega$, set $\eta=\nu-\omega$. The squared momentum transfer $s=q^2$ ranges from $(k_F-p)^2$ to $(k_F+p)^2$. If $a=\Delta(0)>0$ and $\Delta(\nu)$ is an even trial gap, define the gap-map output divided by $a$ as
$$
 R(\omega)=\int_{-\Omega}^\Omega\frac{g^2D}{4k_Fp}\,d\xi\int_{\mathbb R}\frac{d\nu}{2\pi}
 \frac{\Delta(\nu)/a}{\nu^2+\xi^2+\Delta(\nu)^2}
 \int_{(k_F-p)^2}^{(k_F+p)^2}\left(D_{00}+\frac{v^2}{2}W_T\right)ds .
$$
For the screening calculation at each transfer, use the same candidate $\Delta$. At loop frequency $u$ put $u_\pm=u\pm\eta/2$, $A_\pm=(u_\pm^2+\Delta(u_\pm)^2)^{1/2}$, $\boldsymbol n_\pm=(u_\pm,\Delta(u_\pm))/A_\pm$, and $S=A_++A_-$. With $z=vq/S$ and $F_j(z)=\int_0^1 x^j/(1+z^2 x^2)\,dx$, the conserving patch density and transverse current responses are
$$
 \chi=2g^2D(vq)^2\int_0^\infty\frac{1-\boldsymbol n_+\cdot\boldsymbol n_-}{\eta^2 S}F_2(z)\,du,\qquad
 K_T=g^2Dv^2\int_0^\infty\frac{1-\boldsymbol n_+\cdot\boldsymbol n_-}{S}[F_0(z)-F_2(z)]\,du.
$$
Here $D_{00}=1/(s+\chi)$, $W_T=W_0/(1+K_TW_0)$, and $W_0=(s+\eta^2)^{-1}+f$ with $f=0.7/[1+(\eta/0.15)^2]$. The conditional transverse vertex multiplier is $1/(1+fK_T)$. The well-defined zero-frequency limit of the divided density response is used at $\eta=0$ (DS-B99, DS-B99a, DS-B99b).

## Discretizing the outgoing frequency profile

<!-- CLAIMS: C-002 -->
Start with sixteen finite outgoing frequencies and the separate value at infinity. The trial ratio $\Delta(\nu)/a$ is continuous and linear in $\log(1+|\nu|/a)$ between successive finite frequencies. After the last finite point $b$, put $\Delta(\nu)/a=r_\infty+(r_b-r_\infty)(b/\nu)^2$, where $r_b$ and $r_\infty$ are the ratios at $b$ and infinity. The ratios are positive at all sampled iterations. Each candidate has a strictly positive minimum because of interpolation between positive knots and the bounded positive tail. The minimum may lie below $a$. The slope can change at the finite knots. The divided gap difference in the polarization is evaluated from the logarithmic interpolant, or from its derivative at zero transfer wherever the derivative exists. The finite set of slope jumps has measure zero. The interpolant is Lipschitz, so its divided differences remain bounded there, and the inverse-power tail gives an integrable bound at large loop frequency. The profile and its tail remain bounded, and the ultraviolet convergence and forward logarithm of the continuous-transfer map apply to this profile (DS-B99a, DS-B99b).

<!-- CLAIMS: C-003 -->
At a node, the gap condition is $\Delta(\omega)/a=R(\omega)$. A relaxed iteration updates the ratios toward $R(\omega)/R(0)$ and updates the common scale $a$ toward $R(0)=1$. Use two quadrature resolutions for the sixteen nodes, then insert twelve more outgoing frequencies near the range where the output changes rapidly. The transfer magnitude and frequency continue to range over their whole domains in each map evaluation. Here a node is an outgoing frequency at which the equation is enforced. Held-out frequencies test the equation between those nodes (DS-B99a, DS-B99b).

<!-- CLAIMS: C-004 -->
The finest calculation gives $a\simeq2.20\times10^{-14}$ and $\Delta(\infty)\simeq7.08\times10^{-14}$ in model units. The largest absolute residual at a fitting node is $3.23\times10^{-4}$ when the gap is divided by $a$. The largest absolute normalized residual among ten held-out frequencies is about $0.0284$, at $\omega=0.052$. This is a numerical check at specified test frequencies. The computed interpolant goes below $a$ at intermediate frequencies before increasing toward the high-frequency plateau. Wolfram independently checks the asymptotic ratio, obtaining $3.21391$ for the candidate whose stored ratio is $3.21298$ (DS-B99b).

<!-- CLAIMS: C-005 -->
![Interpolated frequency gap and gap-map tests at frequencies between the fitted nodes.](sl2_gap_collocation_figure.pdf)

<!-- CLAIMS: C-006 -->
The calculation approximates the outgoing-frequency dependence at one outgoing momentum in a specified model. The Gaussian conditional vertex is recomputed at the sampled transfers for every profile. The result leaves the unrestricted momentum dependence, a microscopic vertex equation and a uniform residual bound under finer outgoing-frequency collocation open.
