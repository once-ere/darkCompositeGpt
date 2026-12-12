# Pair and gauge inverse responses after one-loop cutoff removal

## Reference theory and regulator

<!-- CLAIMS: C-001 -->
Use one four-component Dirac field of mass $m>0$ in flat four-dimensional Euclidean space. The matrices $\gamma_\mu$ obey $\{\gamma_\mu,\gamma_\nu\}=2\delta_{\mu\nu}I_4$, and $\gamma_5=\gamma_1\gamma_2\gamma_3\gamma_4$. The inverse propagator is $D(P)=i\sum_\mu\gamma_\mu P_\mu+m$. Couple a real neutral pseudoscalar probe to $i\gamma_5$ and a real Abelian probe of unit charge to $i\gamma_\mu$. The first probe tests the neutral particle–antiparticle channel. Define the loop response of two probes as the second derivative of the fermion log determinant, and use its negative in the quadratic effective action of the probes. This is a flat reference calculation with a prescribed fermion mass and local bare quadratic probe terms (DS-B99k).

<!-- CLAIMS: C-002 -->
Set $s=Q^2$ for a real Euclidean transfer $Q$, and write $P_\pm=P\pm Q/2$. Regulate each loop by the Pauli–Villars sum: combine the physical mass with two auxiliary masses $m_j^2=m^2+j\Lambda^2$, for $j=0,1,2$ and coefficients $(c_0,c_1,c_2)=(1,-2,1)$. The cancellation $\sum c_j=\sum c_j m_j^2=0$ removes the first two large-momentum terms. The combined integrable loop can be shifted in momentum, so that these cancellations also apply after Feynman parametrization. Put $t=x(1-x)$ for $0\le x\le1$, and $M_j^2=m_j^2+t s$. The common radial integral of the squared denominators is $I_{2,\Lambda}(x,s)=-(16\pi^2)^{-1}\sum_j c_j\log M_j^2$. This follows by integrating the difference of radial integrands with measure $p^3dp/(8\pi^2)$ (DS-B99k).

## Matched pair and vector responses

<!-- CLAIMS: C-003 -->
The pseudoscalar trace numerator is $4(P_+\cdot P_-+m_j^2)$. Dividing by the two propagator denominators expresses the result as two single-propagator terms minus $2s$ times the product of propagators. In the regulated sum the single-propagator terms can be shifted and give the transfer-zero response. Thus $\Pi_P(s)-\Pi_P(0)=-2s\int_0^1 I_{2,\Lambda}(x,s)\,dx$. Its derivative at $s=0$ is negative and its magnitude grows logarithmically with $\Lambda$. Matching the pair inverse at zero transfer fixes the local mass term, and a separate local term proportional to $s$ is needed to match its derivative (DS-B99k).

<!-- CLAIMS: C-004 -->
The vector numerator is $4[\delta_{\mu\nu}(P_+\cdot P_-+m_j^2)-P_{+,\mu}P_{-,\nu}-P_{+,\nu}P_{-,\mu}]$. After shifting and angular averaging, the scalar multiplying the isotropic term without an explicit $Q$ is an integrated total derivative. The boundary term cancels in the Pauli–Villars sum. The result is $-8\int_0^1 t I_{2,\Lambda}(x,s)\,dx$ times $s\delta_{\mu\nu}-Q_\mu Q_\nu$. This tensor is transverse, meaning its contraction with $Q_\mu$ is zero. The minimally coupled bare vertex satisfies $Q_\mu i\gamma_\mu=D(P_+)-D(P_-)$. In temporal and spatial components $Q=(\eta,\mathbf q)$ with $q=|\mathbf q|$, the tensor has density entry $q^2$ and eigenvalue $s$ in each spatial direction perpendicular to $\mathbf q$. Thus one common scalar response enters both density screening and transverse propagation in this flat reference (DS-B99k).

<!-- CLAIMS: C-005 -->
Specify finite pair curvature $r_P>0$, pair slope $Z_P>0$ and gauge coefficient $Z_V>0$ by matching at $s=0$. Write $K_P$ for the quadratic pair inverse after the value and slope are matched, and $K_T$ for the gauge inverse of one transverse mode after matching $K_T/s$ at zero. At every fixed $s>0$, the cutoff can be removed and the inverse ratios are

<!-- CLAIMS: C-006 -->
$$
 \frac{K_P(s)}{s}=\frac{r_P}{s}+Z_P
      -\frac{1}{8\pi^2}\int_0^1\log\!\left(1+\frac{t s}{m^2}\right)dx,\qquad
 \frac{K_T(s)}{s}=Z_V
      -\frac{1}{2\pi^2}\int_0^1 t\log\!\left(1+\frac{t s}{m^2}\right)dx.
$$

<!-- CLAIMS: C-007 -->
Indeed the matched integrals at finite regulator use $\sum c_j\log(1+t s/m_j^2)$ in place of the logarithm displayed above. The heavy-mass terms tend uniformly to zero on each bounded transfer interval. This gives the explicit cutoff-free quadratic functions with the stated renormalization data (DS-B99k).

## Finite pointwise limits and loss of positivity

<!-- CLAIMS: C-008 -->
For positive $s$ the two logarithmic integrals strictly increase. They diverge to $+\infty$ as $s\to\infty$, as can be seen by restricting $x$ to the interior interval $[1/4,3/4]$. It follows that each inverse ratio is strictly decreasing, starts positive near zero, and has exactly one positive zero. Beyond each zero the corresponding quadratic inverse is negative. The matched local quadratic terms therefore give finite loops at all fixed transfers and fail to give positive inverses at all Euclidean momenta in this one-loop prescription (DS-B99k).

<!-- CLAIMS: C-009 -->
Choose $m^2=1$, $r_P=Z_P=0.02$ and $Z_V=0.01$ in the same reference units. Rust and Wolfram find the pair and transverse zeros at $s\simeq28.023351903168$ and $s\simeq11.710329346899$, respectively. The source reports regulator convergence at $s=4$, and the figure plots the two inverse ratios over a range that brackets their zeros (DS-B99k).

<!-- CLAIMS: C-010 -->
![Matched pair and transverse gauge inverse ratios as functions of Euclidean transfer squared (DS-B99k).](sl2_dirac_pv_response_figure.pdf)

<!-- CLAIMS: C-011 -->
These results apply to a prescribed massive Dirac reference with local matching and one fermion loop. The bare Ward contraction and the transverse response are computed here. A self-consistent gap, a dressed transverse fermion vertex, and matching to the general-coframe noncompact lattice law require additional microscopic information (DS-B99k).
