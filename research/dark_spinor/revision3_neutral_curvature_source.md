# Revision 3 curvature source of the neutral contact condensate

<!-- CLAIMS: C-001 -->
Assume three compact Dirac components on a torsion-free background. Use a real constant pseudoscalar source $s$ in a contact model of coupling $G_P$, and bare mass $m_d>0$. Retain the parity-even determinant modulus, with a proper-time cutoff $\Lambda^{-2}$, at zero temperature and density. Compare the condensed and symmetric backgrounds at the same external metric. Set the bare nonminimal $s^2R$ coefficient to zero for this benchmark. Extract the local coefficients at constant $s$ to first order in curvature. After taking the metric variation at a fixed local source, allow $s$ to follow its adiabatic saddle. A sufficient regime has curvature and inverse variation length squared small compared with $m_d^2$. Derivative operators of the source itself are omitted from the effective action.

<!-- CLAIMS: C-002 -->
In Euclidean signature let $D^2=-\nabla^2+R_E/4$ be the squared massless spin Dirac operator with scalar curvature $R_E$. The Lichnerowicz term combines with the geometric Laplace coefficient to give $R_E/6-R_E/4=-R_E/12$. The normalized Dirac heat trace on a round four-sphere independently approaches $1-\epsilon+O(\epsilon^2)$ for $\epsilon=t/a^2$, proper time $t$ and sphere radius $a$, with $R_E=12/a^2$. At $\epsilon=10^{-3}$ the estimated slope is $-0.99981664$ (DS-G80). [Heat-kernel coefficient, Eq. 4.27](https://arxiv.org/pdf/hep-th/0306138#page=40) · [Dirac spectrum and degeneracies, Eqs. 4.12–4.14](https://arxiv.org/pdf/gr-qc/9505009#page=16).

<!-- CLAIMS: C-003 -->
Write $x=t\Lambda^2$, $J_n(u)=\int_1^\infty dx\,x^{-n}e^{-ux}$, $m=m_d/\Lambda$, $\sigma=s/\Lambda$, $g=G_P\Lambda^2$, and $A=3/(4\pi^2)$. The Euclidean action difference at the retained order has local density $\Lambda^4 v(\sigma)+\Lambda^2 c(\sigma)R_E$, where
$$
\begin{aligned}
v(\sigma) &= \frac{\sigma^2}{2g}+\frac A2[J_3(m^2+\sigma^2)-J_3(m^2)],\\
c(\sigma) &= \frac A{24}[J_2(m^2)-J_2(m^2+\sigma^2)] .
\end{aligned}
$$
This curvature coefficient follows by multiplying the subtracted determinant integrand by $-tR_E/12$ before integrating (DS-G68, DS-G80, DS-G81).

<!-- CLAIMS: C-004 -->
For $m=0.1$ and $g=1.25g_c$, where $g_c=[A J_2(m^2)]^{-1}$, the nonzero flat minimum gives $|\sigma_*|=0.265716426$, $v(\sigma_*)=-0.000227047622$, and $c(\sigma_*)=0.000601385894$. At nonzero $\sigma$ the linear-curvature stationarity condition reads $1/g=A[J_2(m^2+\sigma^2)-(R_E/(12\Lambda^2))J_1(m^2+\sigma^2)]$. Differentiation gives $d\sigma^2/d(R_E/\Lambda^2)=-1/12$ at flatness. The figure compares this linear response with the stationary source obtained from the truncated potential (DS-G81).

<!-- CLAIMS: C-005 -->
Under the continuation to the project’s $(+---)$ Lorentzian convention, use $R_{\rm L}\mapsto -R_E$ and the corresponding action density $-\Delta V+C R_{\rm L}$ with $\Delta V=\Lambda^4 v$ and $C=\Lambda^2 c$. With metric $g_{\mu\nu}$, Einstein tensor $G_{\mu\nu}$ and $T_{\mu\nu}=2(\sqrt{-\det(g_{\alpha\beta})})^{-1}\delta S/\delta g^{\mu\nu}$, its contribution is
$$
\Delta T_{\mu\nu}=\Delta V g_{\mu\nu}+2C G_{\mu\nu}
       +2(g_{\mu\nu}\Box-\nabla_\mu\nabla_\nu)C .
$$
Here $\Box=g^{\alpha\beta}\nabla_\alpha\nabla_\beta$. For this retained local functional on a spatially flat homogeneous FLRW metric the continuity identity is $\dot\rho+3H(\rho+p)=\dot{\Delta V}-R_{\rm L}\dot C$, where $H$ is the Hubble expansion rate and the dot is proper-time differentiation. The retained stationary equation sets the right side to zero. A freely specified constant in the action shifts $\rho$ and $p$ oppositely without altering the stationarity condition. The computed stress is a difference between two backgrounds. An absolute renormalized vacuum source and its cosmological value require an independent renormalization condition (DS-G69, DS-G81, DS-G82).
