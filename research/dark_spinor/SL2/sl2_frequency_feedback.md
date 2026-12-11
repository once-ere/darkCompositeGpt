# Frequency-dependent SL2.2 gap with self-consistent screening in a separable projection

## Pairing model and gap equation

<!-- CLAIMS: C-001 -->
Use the flat, zero-temperature two-species model with equal mass $m=3$, Fermi momentum $k_F=2$, opposite charge magnitudes $g=0.4$, velocity $v=k_F/m$, and one-species density of states $D=mk_F/(2\pi^2)$. The energy $\xi$ relative to the Fermi surface has a constant density of states on the pairing shell $|\xi|<\Omega=0.1$. The Euclidean internal and outgoing frequencies, $\nu$ and $\omega$, range over the whole line. In this model approximate the exchange by the two-term separable kernel
$$
 V(\omega,\nu;\Delta)=g^2D\left[D_{00}(\Delta)+\frac{v^2}{2}W_T(\Delta)P(\omega)P(\nu)\right],\qquad P(\nu)=\frac{\nu^2}{\lambda^2+\nu^2}.
$$
The scale $\lambda=0.006$, the representative transfer momentum $q=0.4$, the representative Euclidean transfer frequency $\eta=0.08$, and the transverse weight $v^2/2$ are model inputs. The screened density covariance $D_{00}$ and total transverse covariance $W_T$ are evaluated at this transfer using the candidate frequency-dependent gap. The gap equation is
$$
 \Delta(\omega)=\int_{-\infty}^{\infty}\frac{d\nu}{2\pi}\int_{-\Omega}^{\Omega}d\xi\ \frac{V(\omega,\nu;\Delta)\Delta(\nu)}{\nu^2+\xi^2+\Delta(\nu)^2}.
$$
The separable form means the right-hand side always belongs to the span of $1$ and $P$. Thus every real solution to this model has the form $\Delta(\nu)=a+bP(\nu)$ with two real coefficients $a,b$. This calculation seeks a positive solution with $a>0$ and $b>0$ (DS-B94, DS-B98).

<!-- CLAIMS: C-002 -->
Put $r=b/a$, $E(\nu)=\sqrt{\nu^2+\Delta(\nu)^2}$, and define dimensionless moments for $j=0,1$ by
$$
 M_j(a,r)=\frac{2}{\pi}\int_0^\infty \frac{\arctan(\Omega/E(\nu))}{E(\nu)}\frac{\Delta(\nu)}{a}P(\nu)^j\,d\nu.
$$
These moments result from integrating $\xi$ analytically and using frequency reflection. Equating the two coefficients in the gap equation gives
$$
 1=g^2D\,D_{00}M_0,\qquad r=\tfrac12 g^2D\,v^2W_TM_1 .
$$
For a positive profile $\Delta/a$ is bounded and $E(\nu)\ge|\nu|$. The arctangent is at most $\Omega/E$, giving an inverse-square integrable tail. The positive gap controls the origin. No auxiliary frequency cutoff is required for these moments (DS-B98).

## Conserving feedback

<!-- CLAIMS: C-003 -->
For the polar cosine $x\in[0,1]$, define the patch energy shift $\delta=vqx/2$. In the response loop set $\nu_\pm=\nu\pm\eta/2$, $A_\pm=\sqrt{\nu_\pm^2+\Delta(\nu_\pm)^2}$, and $\boldsymbol n_\pm=(\nu_\pm,\Delta(\nu_\pm))/A_\pm$. Use the spatial patch response from the temporal Wilson-line gauge completion,
$$
 J(\eta,\delta)=\int_{-\infty}^{\infty}\frac{(A_++A_-)(1-\boldsymbol n_+\cdot\boldsymbol n_-)}{2[(A_++A_-)^2+4\delta^2]}\,d\nu.
$$
The density and transverse coefficients are $\chi=2g^2D\int_0^1(vqx/\eta)^2J(\eta,vqx/2)\,dx$ and $K_T=g^2Dv^2\int_0^1(1-x^2)J(\eta,vqx/2)\,dx$. The density uses the Ward identity for the completed neutral quadratic block. With auxiliary covariance $f=0.7/[1+(\eta/0.15)^2]$, put $W_0=1/(q^2+\eta^2)+f$. The two screened covariances in the gap equation are $D_{00}=1/(q^2+\chi)$ and $W_T=W_0/(1+W_0K_T)$. The conditional transverse vertex multiplier is $Z_T=1/(1+fK_T)$. The bounded rational gap has $\Delta^\prime(\nu)=O(|\nu|^{-3})$. Hence $|\boldsymbol n_+-\boldsymbol n_-|=O(|\nu|^{-2})$ at fixed transfer. The integrand in $J$ has an integrable $O(|\nu|^{-5})$ tail. Inserting the candidate gap in $J$ at each residual evaluation updates the density screening, transverse screening and conditional vertex simultaneously (DS-B94, DS-B97, DS-B98).

## Solution of the two coefficient equations

<!-- CLAIMS: C-004 -->
A numerical positive solution gives $a\simeq0.00372868$, $r\simeq0.214698$, and $\Delta(\infty)=a(1+r)\simeq0.00452922$ in model units. At the specified transfer, $\chi\simeq0.05927286$, $K_T\simeq0.00692201$, $D_{00}\simeq4.56053$, $W_T\simeq6.27012$, and $Z_T\simeq0.99624180$. Rust resolves the nonlinear equations on four grids. The last two roots differ in $a$ by less than $7\times10^{-10}$. Wolfram independently uses adaptive quadrature and a two-variable root search (DS-B98).

<!-- CLAIMS: C-005 -->
![The computed gap from zero outgoing frequency toward its high-frequency limit.](sl2_frequency_feedback_figure.pdf)

<!-- CLAIMS: C-006 -->
The solution is frequency dependent at all outgoing frequencies within a prescribed separable kernel. The transfer at which screening and the conditional vertex are evaluated is fixed. The microscopic continuum equation with continuous momentum and transfer dependence and an independently derived transverse interaction remains NOT COMPUTED.
