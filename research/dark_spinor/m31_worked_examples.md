# Worked examples of the M31 loop, spinors, and pairs

## A Moufang loop and two super-loop examples

<!-- CLAIMS: C-001 -->
Write $\mathbf e_0$ for the identity and $\mathbf e_1,\ldots,\mathbf e_7$ for imaginary octonion units. Their squares are $-\mathbf e_0$. In a cyclic triple $(a,b,c)$ the product $\mathbf e_a\mathbf e_b=\mathbf e_c$ changes sign when the factors exchange. The seven triples are $(1,2,3)$, $(1,4,5)$, $(2,4,6)$, $(3,4,7)$, $(1,7,6)$, $(2,5,7)$, and $(3,6,5)$. The sixteen signed units form a loop: multiplying by a fixed signed unit permutes the elements, so left and right division have unique solutions. For $\mathbf e_1,\mathbf e_2,\mathbf e_4$ one bracketing gives $\mathbf e_7$ and the other $-\mathbf e_7$. A Moufang loop satisfies identities that preserve certain rearrangements. For example, $(zx)(yz)=(z(xy))z$ for loop elements $x,y,z$ even though unrestricted reassociation fails. The exact table check covers all ordered unit triples and signs extend by multilinearity (DS-G22).

<!-- CLAIMS: C-002 -->
The real norm-one octonions give a smooth example with the unit real quaternions as the connected group $\mathrm{SU}(2)$. The unit bi-octonions, whose coefficients are complex and whose algebraic norm is the sum of the squares without complex conjugation, contain the unit bi-quaternions $\mathrm{SL}(2,\mathbb C)$. For example $w=(5/4)\mathbf e_0+(3i/4)\mathbf e_4$ lies on the complex unit-norm locus, since $(5/4)^2+(3i/4)^2=1$ with $i^2=-1$ (DS-G22).

<!-- CLAIMS: C-003 -->
In either example write an element as $a+b\mathbf e_4$ with quaternion parts $a,b$. For a norm-one element $g$ in the quaternion subalgebra, the action is $a+b\mathbf e_4\mapsto gag^{-1}+(bg^{-1})\mathbf e_4$. It acts by group conjugation on the quaternion subalgebra and by a two-component spin representation on the complementary directions. This is the automorphism required in the supplied definition of super-loop. The bi-quaternion case gives the Lorentz super-loop, with $\mathrm{SL}(2,\mathbb C)$ as the spin cover of the connected proper Lorentz group (L-S03, L-S09). The underlying loop and its automorphisms are specified in Definitions 6.1–6.2 and Theorems 6.3 and 6.12 of context_M31.md.

## Eight real spinor-charge directions

<!-- CLAIMS: C-004 -->
Write $B$ for the matrix of $b$, mapping $\mathbf e_0$ to the two-by-two identity $I_2$ and $\mathbf e_j$ to $-i\sigma_j$ for the three Pauli matrices. Let $\epsilon=i\sigma_2$ and $Z(B)=\epsilon^{-1}B^{\mathsf T}$ with transpose $\mathsf T$. At the identity of the complex loop, the spinor-charge tangent directions are $\mathbf e_{4+j}$ and $i\mathbf e_{4+j}$ for $j=0,1,2,3$. Their images are the four matrices $Z(I_2),Z(-i\sigma_j)$ and $i$ times those four matrices. They have rank eight as real coordinate vectors. For example the direction $\mathbf e_4$ gives $Z=-\epsilon$, and $\mathbf e_6$ gives $Z=I_2$. A spin transformation $s\in\mathrm{SL}(2,\mathbb C)$ acts on $Z$ by left multiplication. The spin lift of a $2\pi$ rotation is $s=-I_2$, which sends every direction to its negative (L-S09, DS-G23).

<!-- CLAIMS: C-005 -->
The two columns of $Z$ carry an additional compact doublet action $Z\mapsto ZU^{\mathsf T}$ for $U\in\mathrm{SU}(2)$. These are commuting coordinates at a point in the loop construction. Treating them as anticommuting quantum fields would be an additional physical postulate.

## A Dirac spinor, doublet, and triplet

<!-- CLAIMS: C-006 -->
Use the M31 Dirac ordering with upper two components transforming by $(s^\dagger)^{-1}$ and lower two by $s$. For $s=\operatorname{diag}(2,1/2)$ the column $(1,0,1,0)^{\mathsf T}$ becomes $(1/2,0,2,0)^{\mathsf T}$. Before the boost the column is an unnormalized positive-energy rest spinor since $\gamma^0$ exchanges the two equal two-component blocks. In the contextual isodoublet of Dirac spinors, put that column in the first internal slot and zero in the other. The rotation $U=\epsilon$ maps $(1,0)^{\mathsf T}$ to $(0,-1)^{\mathsf T}$, so the entire spinor moves to the second slot with a minus sign. This doublet is a two-component representation. A triplet can instead be realized by traceless Hermitian matrices $X=\sum_j X_j\sigma_j$ with $X_j$ real, transforming by $X\mapsto UXU^\dagger$. In the same example $U\sigma_3U^\dagger=-\sigma_3$. An isovector is such a three-component object (DS-G23, DS-G24).

## Spin-zero pair and internal transformation

<!-- CLAIMS: C-007 -->
Let $\theta_1,\theta_2$ be independent Grassmann variables, so they anticommute. In an eight-component test field $\Phi$ indexed in order by Dirac component then internal index, put $\theta_1,\theta_2$ into Dirac components one and two of the first internal slot. Let $S_{\rm pairmat}=\operatorname{diag}(-\epsilon,-\epsilon)$, the M31 spin-singlet matrix, and $\otimes$ the Kronecker product. The first isovector matrix is $Y_1=S_{\rm pairmat}\otimes(\epsilon\sigma_1)$. Because $\epsilon\sigma_1=\operatorname{diag}(1,-1)$, the two nonzero fields give $\Phi^{\mathsf T}Y_1\Phi=-2\theta_1\theta_2$. The internal singlet matrix $S_{\rm pairmat}\otimes\epsilon$ is symmetric, so its Grassmann contraction is zero. This is an internal selection rule for the contextual doublet (DS-G24).

<!-- CLAIMS: C-008 -->
For constituent spin, let $\lvert\uparrow\rangle,\lvert\downarrow\rangle$ be the two eigenvectors of $\sigma_3$ with eigenvalues $+1,-1$. Each of the three total spin matrices $(\sigma_j\otimes I_2+I_2\otimes\sigma_j)/2$ annihilates $(\lvert\uparrow\downarrow\rangle-\lvert\downarrow\uparrow\rangle)/\sqrt2$. This is the spin-zero state. Spin and internal rotations act on distinct slots. A macroscopic condensate of the context's pair is a separate many-body hypothesis. The proposed dark model in this project uses a compact adjoint field, whose internal pairing was checked separately (DS-G24, DS-G11, DS-G12).
