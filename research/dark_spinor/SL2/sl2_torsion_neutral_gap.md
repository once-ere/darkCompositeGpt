# The neutral pseudoscalar gap driven by the Einstein–Cartan contact

## Extracting the singlet coupling from the torsion term

<!-- CLAIMS: C-001 -->
Use one massless Dirac field with three internal components $\psi_A$, $A=1,2,3$, transforming as the triplet of the compact internal group in SL2.3. The Lorentz signature is $(+---)$, $\bar\psi=\psi^\dagger\gamma^0$, and $\gamma^5=i\gamma^0\gamma^1\gamma^2\gamma^3$. With the curvature and minimal spin connection convention of the project, algebraically eliminating the independent contorsion gives the local contact density per invariant volume $(3\kappa/16)J_5^\mu J_{5\mu}$, where $J_5^\mu=\sum_A\bar\psi_A\gamma^\mu\gamma^5\psi_A$ and $\kappa=8\pi G_N$ for Newton's constant $G_N$. This input applies to the auxiliary spin connection of Einstein–Cartan gravity. Use flat geometry for the fermion saddle below (DS-G97e, DS-B99m).

<!-- CLAIMS: C-002 -->
A Fierz identity exchanges the two spinor index pairs in a product of two matrices. Set $P=i\gamma^5$ and $A^\mu=\gamma^\mu\gamma^5$. In index order $(a b)(c d)$, with spinor indices $a,b,c,d$ from one to four, the exchange identity is

<!-- CLAIMS: C-003 -->
$$
 (A^\mu)_{ab}(A_\mu)_{cd}
 =-(I_4)_{ad}(I_4)_{cb}-P_{ad}P_{cb}
  -\tfrac12(\gamma^\mu)_{ad}(\gamma_\mu)_{cb}
  -\tfrac12(A^\mu)_{ad}(A_\mu)_{cb}.
$$

<!-- CLAIMS: C-004 -->
Repeated $\mu$ is summed. Both Rust and Wolfram verify every complex tensor entry using Dirac matrices. The exchange of anticommuting fields to form the new bilinears contributes one additional minus sign. Therefore the pseudoscalar term of the contact is $(3\kappa/16)\sum_{A,B}P_{AB}P_{BA}$, with $P_{AB}=\bar\psi_A i\gamma^5\psi_B$. Its internal singlet part is $(\kappa/16)(\sum_A P_{AA})^2$: the trace decomposition of a three-by-three matrix gives the singlet contribution $(\operatorname{tr}P_{AB})^2/3$ to the trace of its matrix square. The singlet is neutral under the vector particle-number symmetry. Retain this singlet channel and denote its coefficient by $G_P=\kappa/16$. The exchange identity also gives other channels. Selecting this one defines the following projection (DS-G97e, DS-B99m).

## Solving the constant saddle with a fixed regulator

<!-- CLAIMS: C-005 -->
Introduce a real auxiliary variable $\Delta$ conjugate to the singlet pseudoscalar. Completing the square gives its Euclidean cost $\Delta^2/(4G_P)$ and a pseudoscalar mass insertion in the flat Dirac determinant. With vanishing bare mass and uniform $\Delta$, the determinant per color and momentum is $(p^2+\Delta^2)^2$. Use the Pauli–Villars combination with mass squares $\Delta^2+j\Lambda^2$ for $j=0,1,2$, coefficients $c_j=(1,-2,1)$, and regulator mass $\Lambda>0$. There are three color components. Let $\mathcal V(\Delta)$ be the regulated homogeneous effective potential density, with its value at $\Delta=0$ subtracted. The derivative is

<!-- CLAIMS: C-006 -->
$$
 \mathcal V'(\Delta)=\Delta\left[\frac{8}{\kappa}
       -\frac{3\Lambda^2}{4\pi^2} f\!\left(\frac{\Delta^2}{\Lambda^2}\right)\right],
 \qquad f(y)=y\log y-2(y+1)\log(y+1)+(y+2)\log(y+2).
$$

<!-- CLAIMS: C-007 -->
Here $y\log y$ is taken to be zero at $y=0$. The factor $3$ is the number of internal components, and the positive term $8/\kappa$ is $1/(2G_P)$. The loop follows by differentiating the log determinant before angular integration. The radial Pauli–Villars sum gives $\Lambda^2f(y)/(16\pi^2)$ for the single-propagator integral (DS-B99m).

<!-- CLAIMS: C-008 -->
For $y>0$, the same function satisfies $f(y)=\int_0^1\int_0^1(y+a+b)^{-1}\,da\,db$, by taking the double difference of $y\log y$. It decreases strictly, starts at $2\log 2$, and tends to zero. Thus the critical value of the dimensionless product $\kappa\Lambda^2$ is $16\pi^2/(3\log 2)\simeq75.940423066600$. At or below it the potential is minimized at $\Delta=0$. Above it there are two opposite nonzero minima. This follows from the sign of the bracket along the positive half-axis and the evenness of the potential. Let $\zeta=\kappa\Lambda^2/[16\pi^2/(3\log 2)]$. The positive gap magnitude solves $f(\Delta^2/\Lambda^2)=2\log 2/\zeta$. For $\zeta=1.1,1.5,2$, the ratios $|\Delta|/\Lambda$ are approximately $0.184163678986$, $0.496055881407$, and $0.749788892093$. In units of $M_{\rm Pl}=G_N^{-1/2}$ the critical regulator mass is about $1.738267363752 M_{\rm Pl}$ in this prescription (DS-B99m).

<!-- CLAIMS: C-009 -->
![Neutral pseudoscalar saddle in the torsion-derived singlet projection (DS-B99m).](sl2_torsion_neutral_gap_figure.pdf)

## What happens when this gap cutoff is removed

<!-- CLAIMS: C-010 -->
The double integral gives $y f(y)\to1$ as $y\to\infty$. With fixed $\kappa>0$, the root therefore runs to $|\Delta|/\Lambda^2\to\sqrt{3\kappa/(32\pi^2)}$ as $\Lambda\to\infty$. This saddle has no finite nonzero fixed-coupling gap limit. Holding a finite nonzero gap instead requires a cutoff-dependent coupling with $\kappa\Lambda^2$ tending to its critical value. The derivative matching problem at nonzero transfer is separate from tuning this zero-momentum saddle (DS-B99k, DS-B99m).

<!-- CLAIMS: C-011 -->
The bare singlet strength here is derived from the algebraic torsion term, and the gap is solved in the resulting flat one-channel projection. The result does not select a vacuum among competing scalar, vector, axial and pseudoscalar channels in the full theory. It does not construct a coupled noncompact gauge limit or give the gap, screening and dressed vertex in that limit (DS-B99m).
