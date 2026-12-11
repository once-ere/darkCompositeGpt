# Revision 3 matching two regulated contact vacua

<!-- CLAIMS: C-001 -->
Assume the zero-density neutral pseudoscalar contact saddle with three Dirac components in the compact index, a bare fermion mass $m_d$, and a real source $s$ multiplying the same pseudoscalar bilinear in both models. Let $\Lambda_3$ be the sharp spatial cutoff and $\Lambda_{\rm PT}$ the Euclidean proper-time cutoff scale. Use units of $\Lambda_3$ throughout. Set $m=m_d/\Lambda_3$, $\sigma=s/\Lambda_3$, $a=m^2+\sigma^2$, $R=\Lambda_{\rm PT}/\Lambda_3$, and $g_i=G_i\Lambda_3^2$, where $G_i$ is each contact coupling. Potentials are measured relative to the corresponding symmetric saddle and in units of $\Lambda_3^4$.

<!-- CLAIMS: C-002 -->
Write $A=3/\pi^2$ and $J_n(z)=\int_1^\infty dt\,t^{-n}e^{-zt}$. The two dimensionless potentials in the common source coordinate are
$$
\begin{aligned}
v_3(\sigma)&=\frac{\sigma^2}{2g_3}
  -A\int_0^1 dp\,p^2\big(\sqrt{p^2+a}-\sqrt{p^2+m^2}\big),\\
v_{\rm PT}(\sigma)&=\frac{\sigma^2}{2g_{\rm PT}}
  +\frac{AR^4}{8}\big[J_3(a/R^2)-J_3(m^2/R^2)\big],
\end{aligned}
$$
where $p$ is the loop momentum in spatial-cutoff units. The rest mass is fixed at $m=0.1$ and the spatial model at $g_3=1.25$ times its critical coupling. Determine the proper-time parameters by matching the nonzero source and the curvature with respect to this chosen source coordinate (DS-G56, DS-G57, DS-G68, DS-G70).

<!-- CLAIMS: C-003 -->
At the common nonzero stationary point, the proper-time conditions are
$$
\frac{1}{g_{\rm PT}}=\frac{AR^2}{4}J_2(a/R^2),
\qquad
v_3''(\sigma)=\frac{A\sigma^2}{2}J_1(a/R^2).
$$
The spatial curvature is $A\sigma^2[\operatorname{asinh}(1/\sqrt a)-1/\sqrt{1+a}]$. The match gives $|\sigma|\simeq0.447798738$, $v_3''\simeq0.0373168824$, $R\simeq1.027112315$, $g_3\simeq8.43551318$ and $g_{\rm PT}\simeq21.70343046$. Curvature here refers to the unrescaled source, with no kinetic normalization or pole matching imposed (DS-G57, DS-G70).

<!-- CLAIMS: C-004 -->
With both symmetric saddles set to zero, the matched minima have $v_3\simeq-0.001221233001$ and $v_{\rm PT}\simeq-0.001240095817$. Their difference is about $-1.88628\times10^{-5}\Lambda_3^4$ in physical units. Matching these two source-space conditions leaves a residual difference in the vacuum potential changes. This calculation leaves matching of the dynamical response and the absolute renormalized stress open (DS-G69, DS-G71).
