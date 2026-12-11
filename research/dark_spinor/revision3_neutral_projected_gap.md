# Revision 3 instantaneous projected gap bound

<!-- CLAIMS: C-001 -->
Assume a zero-density, equal-time scalar gap equation for the neutral pseudoscalar. Keep the static metric part of vector exchange and only the crossed compact and Dirac singlet pseudoscalar projection. Freeze the bare fermion mass $m_d>0$ and the unpaired kinetic operator. Restrict the fermion momentum to a sharp ball of radius $\Lambda$. This defines the instantaneous model. Retarded exchange, vertex and self-energy feedback, longitudinal terms and mixing with other bilinears remain NOT COMPUTED here.

<!-- CLAIMS: C-002 -->
In the retained projection, the singlet weights are $4/9$ for the two massive adjoint components together and $2/9$ for the residual massless component. Write $E_k=\sqrt{k^2+m_d^2}$, $g_d^2=4\pi\alpha_d$ and $I_M(p,k)$ for the angular average $\tfrac12\int_{-1}^{1}dy/(p^2+k^2-2pky+M^2)$ of the propagator of mass $M$. The real-valued gap $s(p)$ obeys
$$
s(p)=\frac{3g_d^2}{\pi^2}\int_0^\Lambda k^2\,dk
\left[\frac49 I_{m_Z}(p,k)+\frac29 I_0(p,k)\right]
\frac{s(k)}{\sqrt{E_k^2+s(k)^2}}.
$$
The factor $3/\pi^2$ uses the same normalization as the three-component contact model. The massive term reduces to its matched contact kernel on replacing $I_{m_Z}$ by $m_Z^{-2}$. The massless term retains its distinct finite-transfer angular kernel (DS-G56, DS-G60, DS-B36, DS-G66).

<!-- CLAIMS: C-003 -->
The corresponding positive linear kernel acting on bounded functions uses the weight $1/E_k$ in place of $1/\sqrt{E_k^2+s(k)^2}$. Its largest row sum occurs at $\mathbf p=0$. In three dimensions, each propagator and the cutoff weight $\mathbf1_{k\leq\Lambda}/E_k$ are radial and decreasing. Their convolution is largest at coinciding centers, as seen by writing both as integrals over ball indicators and maximizing each overlap. The massless propagator singularity is integrable in the three-dimensional convolution. The resulting row norm is
$$
\mathcal R=\frac{g_d^2}{3\pi^2}
  \left[4\int_0^\Lambda\frac{k^2\,dk}{(k^2+m_Z^2)E_k}
        +2\operatorname{asinh}\frac{\Lambda}{m_d}\right].
$$
The derivative in the scalar nonlinear factor $s/\sqrt{E_k^2+s^2}$ is bounded by $1/E_k$. Thus the gap map is a contraction in the supremum norm when $\mathcal R<1$, and its only bounded solution is $s=0$ (DS-G66, DS-G67).

<!-- CLAIMS: C-004 -->
At $\alpha_d=0.1$ and $\Lambda=m_Z$, the norm is $0.311492509$ for $m_d=0.1m_Z$ and $0.024072717$ for $m_d=5m_Z$. The norm decreases with mass and increases with cutoff directly from the positive radial integrals. The same contraction conclusion holds for $\Lambda\leq m_Z$ and $m_d\geq0.1m_Z$ at this coupling. A parity-breaking gap in the full gauge theory remains NOT COMPUTED (DS-G66, DS-G67).
