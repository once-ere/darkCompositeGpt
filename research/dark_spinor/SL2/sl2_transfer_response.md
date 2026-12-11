# Exact polar-angle integration of the conserving SL2.2 response

<!-- CLAIMS: C-001 -->
Use two oppositely charged species with mass $m=3$, Fermi momentum $k_F=2$ and charge magnitude $g=0.4$. Let $v=k_F/m$, $D=mk_F/(2\pi^2)$, $\chi_N=2g^2D$ and $K_{\rm dia}=\chi_Nv^2/3$. In the flat, linearized patch model, choose the even frequency gap $\Delta(\nu)=a[1+r\nu^2/(\lambda^2+\nu^2)]$ with $a,\lambda>0$ and $r\ge0$. For internal frequency $\nu$ and transferred frequency $\eta$, set $\nu_\pm=\nu\pm\eta/2$, $A_\pm=\sqrt{\nu_\pm^2+\Delta(\nu_\pm)^2}$, $\boldsymbol n_\pm=(\nu_\pm,\Delta(\nu_\pm))/A_\pm$, and $S=A_++A_-$. Here the two-dimensional unit vectors are real. With transferred spatial momentum of magnitude $q$ and polar cosine $x$, the response from the temporally gauged paired block has kernel $S(1-\boldsymbol n_+\cdot\boldsymbol n_-)/[2(S^2+(vqx)^2)]$, integrated over real $\nu$. Define $z=vq/S$ (DS-B97, DS-B99).

<!-- CLAIMS: C-002 -->
The angular weights for the density and one transverse spatial component are $x^2$ and $1-x^2$, with the azimuthal factor $1/2$ included in the transverse prefactor. Define $F_j(z)=\int_0^1 x^j/(1+z^2x^2)\,dx$ for $j=0,2$. The elementary integrals are $F_0(z)=\arctan(z)/z$ and $F_2(z)=(1-F_0(z))/z^2$ with values $1$ and $1/3$ at $z=0$. The integrands before exchange of integrations are nonnegative. Evenness in $\nu$ and the exact angular integrals give
$$
 \chi=\chi_N(vq)^2\int_0^\infty \frac{1-\boldsymbol n_+\cdot\boldsymbol n_-}{\eta^2 S}\,F_2(z)\,d\nu ,
 \qquad K_T=\frac32K_{\rm dia}\int_0^\infty
       \frac{1-\boldsymbol n_+\cdot\boldsymbol n_-}{S}\,[F_0(z)-F_2(z)]\,d\nu .
$$
The density uses the conserving temporal Ward identity and extends to $\eta=0$ by taking the divided-response limit. For the auxiliary Gaussian covariance $f=0.7/[1+(\eta/0.15)^2]$, the conditional transverse vertex multiplier is $Z_T=1/(1+fK_T)$, and the screened covariances are $D_{00}=1/(q^2+\chi)$ and $W_T=W_0/(1+K_TW_0)$ where $W_0=1/(q^2+\eta^2)+f$ (DS-B97, DS-B99).

<!-- CLAIMS: C-003 -->
For stable evaluation let $P=A_+A_-$, $B=\nu_+\nu_-+\Delta(\nu_+)\Delta(\nu_-)$ and $C=\nu_+\Delta(\nu_-)-\nu_-\Delta(\nu_+)$. Since $P^2=B^2+C^2$, for $B\ge0$ use $(1-B/P)/\eta^2=(C/\eta)^2/[P(P+B)]$. The rational gap gives the exact divided difference
$$
 C/\eta=\frac{\Delta(\nu_+)+\Delta(\nu_-)}2-\frac{2\nu^2ar\lambda^2}{(\lambda^2+\nu_+^2)(\lambda^2+\nu_-^2)}.
$$
This extends continuously to zero $\eta$. For $B<0$, the initial expression avoids subtractions of like numbers. At fixed transfer the squared difference of the two unit vectors decays as $O(|\nu|^{-4})$ and $S$ grows linearly, so the internal frequency integral extends to infinity. The integration mesh resolves the region around $\nu=|\eta|/2$ with a hyperbolic change of coordinate and maps the last semi-infinite interval to a finite interval (DS-B97, DS-B99).

<!-- CLAIMS: C-004 -->
For $a=0.03$, $\lambda=0.06$, $r=1$ and $q=0.4$, the static susceptibility is about $0.0466510$. At $\eta=0.09$ it is about $0.0370810$ and the transverse response is about $0.00376886$. Wolfram independently compares the one-dimensional result with the unreduced two-dimensional integral. With the benchmark amplitude $a=3.6\times10^{-14}$, $r=2$, $\lambda=0.006$, and $(q,\eta)=(0.4,0.08)$, the narrow-gap Rust result agrees with the analytic zero-gap limits $\chi_N(1-F_0(vq/|\eta|))$ and $(3/2)K_{\rm dia}(F_0-F_2)(vq/|\eta|)$. At fixed $r,\lambda$ and nonzero $\eta$, the small-$a$ limit follows by domination using $S\ge|\eta|$ near the sign-change points and the integrable tail. At zero gap the unit vectors differ only for $|\nu|<|\eta|/2$, where $S=|\eta|$ (DS-B99).

<!-- CLAIMS: C-005 -->
![Conserving density and current response as spatial transfer varies.](sl2_transfer_response_figure.pdf)

<!-- CLAIMS: C-006 -->
These kernels are available at continuously varying transfers of the prescribed flat paired model. They use a candidate rational gap and the Gaussian conditional transverse vertex. The microscopic transverse interaction and unrestricted gap solution remain NOT COMPUTED.
