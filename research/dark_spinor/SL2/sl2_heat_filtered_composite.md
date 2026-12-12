# A heat-filtered pair composite with the original linearization

## Definition

<!-- CLAIMS: C-001 -->
Use flat Euclidean $\mathbb R^4$. Let $\phi=(\sigma,\pi)$ be the real pair field, with reference $(m,0)$ and mass $m>0$. For $t>0$, let $H_t=\exp(t\Delta)$ be the heat operator, defined here by Fourier multiplier $e^{-t|p|^2}$. The parameter $t$ has units of length squared. It fixes a physical smoothing scale. For scalar functions define the symmetric bilinear product
$$
B_t(u,v)=(H_tu)v+u(H_tv)-(H_tu)(H_tv).
$$

<!-- CLAIMS: C-002 -->
The invariant pair composite is $\chi_t=B_t(\sigma,\sigma)+B_t(\pi,\pi)-m^2$. A constant orthogonal rotation of the two fields commutes with $H_t$ and preserves the sum. Its momentum multiplier for input squares $s,r$ is
$$
w_t(s,r)=e^{-ts}+e^{-tr}-e^{-t(s+r)} .
$$

<!-- CLAIMS: C-003 -->
The multiplier is in $[0,1]$ and is one whenever either input is constant. Thus writing $\sigma=m+a$ and $\pi=b$ gives $\chi_t=2ma+B_t(a,a)+B_t(b,b)$. The linearization is exactly $2ma$ at every transfer. A term proportional to $\langle\chi_t,R\chi_t\rangle$ with real self-adjoint Fourier multiplier $R$ therefore has the same quadratic matching effect about $(m,0)$ as with the former local composite. This comparison uses the uncentered classical polynomial at the reference (DS-B98d, DS-B98l, DS-B98n).

## Removing the field cutoff at fixed heat time

<!-- CLAIMS: C-004 -->
Take the amplitude fluctuation $a$ and phase fluctuation $b$ in the flat matched Gaussian reference. They are centered independent real fields, with momentum covariances $D_\sigma(s)/N$ and $D_\pi(s)/N$. Here $N$ is the fixed fermion component count, and $D_j(s)=\int_{[0,\infty)}(s+\nu)^{-1}d\mu_j(\nu)$ for a finite positive measure in squared spectral mass $\nu$ with total weight $S_j$. The amplitude measure has support above $4m^2$. The phase measure has a massless atom. In both channels $D_j(|p|^2)\le S_j/|p|^2$ for $p\ne0$. Give each field the momentum cutoff $|p|\le L$, using the same underlying white noise as $L$ varies. The expectations of their filtered squares are finite as $L\to\infty$. In a Gaussian contraction the two momenta are opposite and the multiplier is bounded by $2e^{-t|p|^2}$ (DS-B99q, DS-B98n).

<!-- CLAIMS: C-005 -->
For a smooth compactly supported test $f$, the limiting variance of the centered filtered square in channel $j$ is the integral of $2N^{-2}|\widehat f(p+r)|^2 w_t(|p|^2,|r|^2)^2D_j(|p|^2)D_j(|r|^2)$ against $d^4p\,d^4r/(2\pi)^8$. At finite cutoff the kernel also includes the two input momentum indicators. The two Gaussian pairings give the factor of two. The bound $w_t^2\le2(e^{-2t|p|^2}+e^{-2t|r|^2})$ lets each of the two terms be estimated using a smoothed input. In the first term, the $r$ integral of $|r|^{-2}|\widehat f(p+r)|^2$ is bounded uniformly in $p$. On $|r|\le1$ use the maximum of $|\widehat f|^2$ and the integrability of $|r|^{-2}$, and on $|r|>1$ use $\|\widehat f\|_2^2$. The remaining $p$ factor $e^{-2t|p|^2}/|p|^2$ is integrable. The other term is identical with inputs interchanged. Dominated convergence of this squared kernel proves Gaussian mean-square convergence of each smeared product as $L\to\infty$. The argument accommodates a massless phase covariance. It defines a composite of the fields already used in the model (DS-B98l, DS-B98n).

## Transfer check and the limit of zero heat time

<!-- CLAIMS: C-006 -->
For the centered amplitude square, the covariance density at momentum $Q$ is
$$
V_t(Q)=\frac{2}{N^2}\int_{\mathbb R^4}\frac{d^4p}{(2\pi)^4}
 w_t(|p|^2,|Q-p|^2)^2 D_\sigma(|p|^2)D_\sigma(|Q-p|^2).
$$

<!-- CLAIMS: C-007 -->
At $Q=0$, $w_t=2e^{-t|p|^2}-e^{-2t|p|^2}$. In the radial integral the difference between $w_t^2$ and a sharp cutoff at $|p|=t^{-1/2}$ is bounded in absolute integral against $d|p|/|p|$, uniformly in $t$. To see this, set $u=\sqrt{t}|p|$. For $u\le1$, $1-w_t^2\le2(1-e^{-u^2})^2\le2u^4$. Above $u=1$ use $w_t^2\le4e^{-2u^2}$. Since $|p|^2D_\sigma(|p|^2)\le S_\sigma$, the difference in the covariance integral is bounded. It follows from the logarithmic square variance at zero transfer that
$$
\lim_{t\downarrow0}\frac{V_t(0)}{\log(1/(m^2t))}
=\frac{S_\sigma^2}{8\pi^2 N^2}.
$$

<!-- CLAIMS: C-008 -->
This is the variance density at zero transfer. The product constructed above has a positive physical smoothing time. Removing the smoothing is a distinct limit (DS-B98l, DS-B98n).

## Numerical reference

<!-- CLAIMS: C-009 -->
For $m=0.5$ and $N=3$, use $\ell=\log[\nu/(4m^2)]$, $\beta=\sqrt{1-e^{-\ell}}$, $I=\beta^3/(8\pi)$, and $R=.02-.05e^{-\ell}-\beta^2[-2+\beta(\ell+2\log(1+\beta))]/(8\pi^2)$. The amplitude measure has density $I/[\pi(R^2+I^2)]$ in $d\ell$. At $t=0.25$, Rust and Wolfram give $V_t(Q)$ approximately $0.396424632367$, $0.362478772465$, and $0.128973211772$ at $|Q|=0,1,4$, respectively. The coefficient for decreasing $t$ is approximately $6.777629806$. These checks concern the filtered Gaussian composite. The interacting action would also contain products of composites and integrations over geometry, which the mean-square result for a single smeared composite does not establish (DS-B99q, DS-B98l, DS-B98n).

<!-- CLAIMS: C-010 -->
![Zero-transfer amplitude-square variance as the heat time decreases (DS-B98n).](sl2_heat_filtered_composite_figure.pdf)
