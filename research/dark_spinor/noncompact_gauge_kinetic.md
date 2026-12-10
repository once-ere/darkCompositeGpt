# Yang–Mills kinetic sign for the noncompact gauge factor

## Candidate kinetic term

<!-- CLAIMS: C-001 -->
Consider a four-dimensional connection $A_\mu$ valued in the real Lie algebra of $\mathrm{SU}(2,2)$, with metric signature $(+---)$. Let $F_{\mu\nu}=\partial_\mu A_\nu-\partial_\nu A_\mu+[A_\mu,A_\nu]$. Assume a constant, real, symmetric, adjoint-invariant bilinear form $B$ on this Lie algebra in a conventional Yang–Mills term $-\tfrac14 B(F_{\mu\nu},F^{\mu\nu})$. For a weak field lying along one generator $T$, the quadratic energy density is $\tfrac12 B(T,T)(|\boldsymbol E|^2+|\boldsymbol B_{\rm mag}|^2)$, where $\boldsymbol E$ and $\boldsymbol B_{\rm mag}$ are the electric and magnetic field components. This fixes the sign convention for the gauge-energy check (DS-G16).

## Algebraic obstruction

<!-- CLAIMS: C-002 -->
Choose the fundamental Hermitian form $H=\operatorname{diag}(1,1,-1,-1)$. The Lie algebra consists of traceless complex matrices $M$ satisfying $M^\dagger H+HM=0$. Write $E_{ij}$ for a $4\times4$ matrix with a single one at row $i$, column $j$, with $i,j=1,\dots,4$. Define
$$
X=E_{13}+E_{31},\qquad
Y=i(E_{11}-E_{33}),\qquad
Z=i(E_{13}-E_{31}).
$$
All three satisfy the algebra conditions. The adjoint commutator obeys $[X,V_+]=2V_+$ and $[X,V_-]=-2V_-$, where $V_+=Y-Z$ and $V_-=Y+Z$ are both nonzero (DS-G15).

<!-- CLAIMS: C-003 -->
Infinitesimal adjoint invariance imposes $B([X,V],V)+B(V,[X,V])=0$ for any $V$. Taking $V=V_+$ gives $4B(V_+,V_+)=0$. Positive definiteness would give $B(V_+,V_+)>0$, so a positive-definite invariant kinetic form is impossible. The same witness applies to a direct product with the compact dark gauge group because restriction of an invariant positive-definite form to the noncompact subalgebra would still be invariant and positive definite (DS-G15).

## Trace-form example and scope

<!-- CLAIMS: C-004 -->
Take $B_0(M,N)=-\operatorname{Re}\operatorname{tr}(MN)$, where $\operatorname{Re}$ extracts the real part. Cyclicity of the matrix trace gives its invariance. Its values are $B_0(X,X)=-2$ and $B_0(Y,Y)=2$. With electric magnitude one and magnetic magnitude two, the corresponding energy examples are $-5$ and $+5$ in the same units. Reversing the overall sign exchanges the two signs. These are witnesses of the indefinite kinetic term (DS-G16).

<!-- CLAIMS: C-005 -->
A constrained gravitational connection or field-dependent kinetic form uses different hypotheses and requires its own dynamical analysis. A positive-energy completion, the scalar potential that selects a vacuum, and the full particle spectrum are **NOT COMPUTED** here.
