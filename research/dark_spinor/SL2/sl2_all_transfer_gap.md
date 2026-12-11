# Two outgoing-frequency gap conditions with continuous transfer feedback

## Definition of the projected calculation

<!-- CLAIMS: C-001 -->
Take a flat two-species system at zero temperature, with common mass $m=3$, Fermi momentum $k_F=2$, opposite charges of magnitude $g=0.4$, Fermi velocity $v=k_F/m$, and one-species density of states $D=mk_F/(2\pi^2)$. Use a pairing shell $|\xi|<\Omega=0.1$ in energy measured from the Fermi surface and put $p=\sqrt{k_F^2+2m\xi}$. Keep the outgoing momentum at $k_F$. For internal and outgoing frequencies $\nu$ and $\omega$, respectively, the transfer frequency is $\eta=\nu-\omega$. For squared transferred momentum $s=q^2$, the angular limits are $s_\pm=(k_F\pm p)^2$. Use the trial $\Delta(\nu)=a[1+r\nu^2/(\lambda^2+\nu^2)]$ with $a>0$ and $\lambda=0.006$ (DS-B95, DS-B99, DS-B99a).

<!-- CLAIMS: C-002 -->
For each transfer, compute the conserving quadratic density susceptibility $\chi$ and transverse response $K_T$ from this same trial gap. Specifically, set $\nu_\pm=\nu_{\rm loop}\pm\eta/2$, $A_\pm=\sqrt{\nu_\pm^2+\Delta(\nu_\pm)^2}$, $\boldsymbol n_\pm=(\nu_\pm,\Delta(\nu_\pm))/A_\pm$, and $S=A_++A_-$. Here $\nu_{\rm loop}$ is the loop frequency for polarization, independent of the gap integration variable $\nu$. Put $F_j(z)=\int_0^1 x^j/(1+z^2x^2)\,dx$ with $z=vq/S$. In the temporally gauged paired model,
$$
 \chi=2g^2D(vq)^2\int_0^\infty\frac{1-\boldsymbol n_+\cdot\boldsymbol n_-}{\eta^2 S}F_2(z)\,d\nu_{\rm loop},
 \qquad K_T=g^2Dv^2\int_0^\infty\frac{1-\boldsymbol n_+\cdot\boldsymbol n_-}{S}\,[F_0(z)-F_2(z)]\,d\nu_{\rm loop}.
$$
The density uses the continuous limit of the divided difference at $\eta=0$. Write $D_{00}=1/(s+\chi)$ and $W_T=W_0/(1+W_0K_T)$, where $W_0=(s+\eta^2)^{-1}+f(\eta)$ and $f(\eta)=0.7/[1+(\eta/0.15)^2]$. The conditional transverse vertex multiplier is $(1+fK_T)^{-1}$. The gap map output divided by $a$ is
$$
 R(\omega)=\int_{-\Omega}^{\Omega}\frac{g^2D}{4k_Fp}\,d\xi\int_{-\infty}^{\infty}\!
 \frac{d\nu}{2\pi}\frac{\Delta(\nu)/a}{\nu^2+\xi^2+\Delta(\nu)^2}\int_{s_-}^{s_+}
 [D_{00}+\tfrac12v^2 W_T]\,ds .
$$
Thus both covariances are evaluated at the transfers throughout the gap integral and are updated for each candidate gap. The transverse vertex remains the conditional Gaussian vertex of the specified model (DS-B95, DS-B99, DS-B99a).

## Cutoff removal and two closure conditions

<!-- CLAIMS: C-003 -->
Positivity of $\chi,K_T$ gives $0<D_{00}\le1/s$ and $0<W_T\le1/s+0.7$. The angular integral of these bounds grows at most logarithmically near $\xi=0$. The internal frequency integration is absolutely convergent because $\Delta/a$ is bounded and $\Delta(\nu)\ge a$ for the tested nonnegative $r$. The frequency denominator controls the inverse-square tail. For fixed $q$ at large $|\eta|$, split the polarization integral at $|\nu_{\rm loop}|=|\eta|$. Inside, $S\ge|\eta|$, so the integral of $(1-\boldsymbol n_+\cdot\boldsymbol n_-)/S$ is bounded. Outside, the unit-vector difference is bounded by a constant times $|\nu_{\rm loop}|^{-1}$ because the gap is bounded and the two frequencies have the same sign. The integrable tail gives a uniform bound on the same integral, and hence $\chi=O(q^2/\eta^2)$. Also $W_T\le W_0\to0$. Dominated convergence in the gap map then gives $R(\infty)$ by replacing the angular integral with $\log(s_+/s_-)$. This takes the outgoing-frequency limit while keeping the full internal frequency line (DS-B96, DS-B99, DS-B99a).

<!-- CLAIMS: C-004 -->
Find a rational trial satisfying two conditions, $R(0)=1$ and $R(\infty)=1+r$. First solve the latter at fixed $a$, then find a zero of $R(0)-1$ in $\log(\Omega/a)$. Numerically one uses $\xi=\pm a\sinh u$ and $\nu=a\cosh u\tan\theta$ on the positive frequency half-line, accounting also for the negative sign of $\nu$. Positivity and the integrable logarithm permit angular integration in $\log s$ with $s_->0$ except at the single energy point $\xi=0$, which has measure zero. The tangent maps the whole half-line to $0<\theta<\pi/2$. The finite energy shell remains part of the model (DS-B95, DS-B99a).

## Result and residual at other outgoing frequencies

<!-- CLAIMS: C-005 -->
On the finest Rust grid the two-condition solution has $a\simeq1.23\times10^{-12}$, $r\simeq1.70$, and $\Delta(\infty)\simeq3.31\times10^{-12}$. The last two grids differ by about two percent in these gap magnitudes. Wolfram independently evaluates the asymptotic condition at this candidate and finds $R(\infty)\simeq2.70155$, versus $1+r\simeq2.70114$. The archived scalar gap tested with $r=0$ gives $R(0)\simeq0.99848$ on the finest grid. This checks the transfer integration near the archived zero-frequency benchmark (DS-B95, DS-B99a).

<!-- CLAIMS: C-006 -->
At finite $\omega=0.02$, the trial value divided by $a$ is about $2.56$ and the right-hand side of the gap map divided by $a$ is about $0.935$. The difference is about $-1.63$. The large numerical mismatch shows the limits of the computed rational profile across outgoing frequencies within this projected kernel. The plot compares the trial and its gap-map image. The all-transfer integrations in this calculation test a two-condition profile at a fixed outgoing momentum. The unrestricted momentum- and frequency-dependent microscopic solution remains NOT COMPUTED (DS-B99a).

<!-- CLAIMS: C-007 -->
![Test of the two-condition gap profile between its matching points.](sl2_all_transfer_gap_figure.pdf)
