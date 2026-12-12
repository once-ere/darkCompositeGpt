# Gap, pair fluctuations and vector response in one torsion-derived saddle

## A common regulated approximation

<!-- CLAIMS: C-001 -->
Use the scalar and neutral pseudoscalar singlet channels of the local Einstein–Cartan axial contact. For $N$ internal Dirac components, their common coefficient is $G=3\kappa/(16N)$ for gravitational coupling $\kappa>0$; the physical triplet corresponds to $N=3$. This follows from Dirac-index exchange and the $1/N$ factor in the internal trace projection. Omit the other exchange channels and use flat Euclidean geometry with zero bare Dirac mass. Introduce two real auxiliary fields $\sigma,\pi$ with Euclidean cost $(\sigma^2+\pi^2)/(4G)$ and Dirac operator $D=\gamma_\mu(\partial_\mu+iA_\mu)+\sigma+i\gamma_5\pi$. The matrices obey the Euclidean Clifford relation $\{\gamma_\mu,\gamma_\nu\}=2\delta_{\mu\nu}I_4$, and $\gamma_5$ is the ordered product of the four matrices. The Abelian field $A_\mu$ has unit vertex charge and bare Maxwell term $NF_{\mu\nu}F_{\mu\nu}/(4\bar g_0^2)$, with $F_{\mu\nu}=\partial_\mu A_\nu-\partial_\nu A_\mu$. This gauging is of the vector number current of the flat model (DS-B99m, DS-B99n).

<!-- CLAIMS: C-002 -->
Use the parity-even determinant prescription $-\tfrac N2\sum_{j=0}^2c_j\operatorname{Tr}\log(D^\dagger D+j\Lambda^2)$ in the effective action, with $c=(1,-2,1)$ and regulator mass $\Lambda>0$. For the homogeneous background at $A=0$ one can orient the two-component order parameter as $(\sigma,\pi)=(m,0)$, with $m>0$. This calculation uses the nonzero broken saddle. The pseudoscalar-oriented saddle is a rotation of the same order parameter at zero background probe within this projection. The gap magnitude $m$ obeys the previously tested stationary condition $1/(2G)=4N I_1$, where $I_1=\sum_jc_j\int d^4p/(2\pi)^4\,[p^2+m^2+j\Lambda^2]^{-1}$ (DS-B99m, DS-B99n).

## Response from the same Dirac determinant

<!-- CLAIMS: C-003 -->
Let $Q$ be a real Euclidean transfer, $s=Q^2$, and $t=x(1-x)$ for $0\le x\le1$. Define
$I_{2,\Lambda}(x,s)=(16\pi^2)^{-1}\log[(m^2+t s+\Lambda^2)^2/((m^2+t s)(m^2+t s+2\Lambda^2))]$.
This is the common Pauli–Villars radial integral of the squared denominator after Feynman parametrization. Write $J_\Lambda(s)=\int_0^1 I_{2,\Lambda}(x,s)dx$. The logarithm is strictly positive when $m,\Lambda>0$ (DS-B99n).

<!-- CLAIMS: C-004 -->
At $A=0$, the squared Dirac operator is $-\partial^2+\sigma^2+\pi^2-\gamma_\mu\partial_\mu\sigma-i\gamma_\mu\gamma_5\partial_\mu\pi$. Its variations at the saddle are $2mI_4-i\gamma\cdot Q$ in the amplitude direction and $\gamma\cdot Q\,\gamma_5$ in the phase direction. The amplitude is a change of the gap magnitude and the phase is a change of the orientation in the two-dimensional field space. The product of two opposite-transfer variations has traces $4(4m^2+s)$ and $4s$, respectively. The common two-probe contact from the second derivative of $\sigma^2+\pi^2$ cancels the auxiliary inverse $1/(2G)$ by the same stationary equation that determines the gap. The regulator is applied to the squared operator before differentiating the probes (DS-B99n).

<!-- CLAIMS: C-005 -->
The inverse response in each of the three sectors is therefore

<!-- CLAIMS: C-006 -->
$$
 \begin{aligned}
 K_\sigma(s)/N &= 2(s+4m^2)J_\Lambda(s),\\
 K_\pi(s)/N &= 2s J_\Lambda(s),\\
 K_T(s)/N &= s\left[\bar g_0^{-2}
                   +8\int_0^1 t\,I_{2,\Lambda}(x,s)\,dx\right].
 \end{aligned}
$$

<!-- CLAIMS: C-007 -->
Here $K_T$ is the inverse for one transverse vector component. The vector tensor is $(s\delta_{\mu\nu}-Q_\mu Q_\nu)$ times the coefficient multiplying $s$ in this expression. In temporal and spatial components it gives the density coefficient by replacing $s$ in front of the bracket by $|\mathbf Q|^2$. The trace in the phase–vector probe is zero, and the amplitude–vector trace is proportional to the dot product of the middle loop momentum and the vector probe, odd under reversal of that middle momentum. The integrated mixed responses vanish in this shift-invariant prescription. The amplitude and phase checks are exact in the Gaussian determinant about this saddle (DS-B99k, DS-B99n).

## Leading vertex and the cutoff test

<!-- CLAIMS: C-008 -->
The factor $N$ in the fermion determinant and bare auxiliary quadratic terms makes the auxiliary and vector covariance of order $1/N$ at nonzero transfer. At leading order in this expansion the homogeneous gap is $m$, the inverse propagator is $i\gamma\cdot P+m$, and the charge-one vertex is $i\gamma_\mu$. The vanishing mixed responses imply that a vector probe does not induce a first-order change in the saddle's amplitude or phase. Inserting a fluctuating auxiliary or vector line in the fermion self-energy or in the three-point vertex introduces a factor $1/N$. Thus there is no transverse vertex correction at leading order, and the subleading dressing of order $1/N$ requires a further calculation. The three inverses above use the same mass and coupling as this leading saddle for every transfer (DS-B99n).

<!-- CLAIMS: C-009 -->
As a check, take $\Lambda=1$, the saddle coupling equal to $1.5$ times its critical value, and $\bar g_0^{-2}=1$. This gives $m\simeq0.496055881407$. At $s=1$ the per-component amplitude inverse, phase inverse and vector inverse are approximately $0.017872446622$, $0.009006992377$ and $1.005551397301$. At $s=0$, the phase inverse is zero while the amplitude inverse is approximately $0.012876786610$. Rust and Wolfram obtain these values independently (DS-B99n).

<!-- CLAIMS: C-010 -->
Holding $m>0$ fixed while raising $\Lambda$ requires tuning $\kappa$ by the gap equation. At every fixed transfer, $I_{2,\Lambda}$ still grows as $\log(\Lambda^2)/(16\pi^2)$ up to a finite term in fixed units. The phase slope and the vector-loop slope diverge. The amplitude inverse at zero also diverges as $8Nm^2J_\Lambda(0)$. A chiral-symmetric wavefunction term can subtract the common momentum-dependent slope of the two pair modes. The remaining amplitude curvature requires its own subtraction, for example from a local term proportional to $(\sigma^2+\pi^2-m^2)^2$ whose first derivative vanishes at the saddle. Gauge normalization requires separate matching. Thus tuning the homogeneous gap alone does not remove the cutoff dependence of the coupled response (DS-B99n).

<!-- CLAIMS: C-011 -->
![Regulator dependence of three responses at fixed gap (DS-B99n).](sl2_torsion_saddle_response_figure.pdf)

<!-- CLAIMS: C-012 -->
The leading result concerns the stated flat projected model with a parity-even determinant and finite cutoff. The full noncompact geometry measure and the subleading self-consistent momentum-dependent gap and vertex are independent unresolved problems (DS-B99n).
