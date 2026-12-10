# Local gauge covariance of the constrained Cartan branch

## Full group and residual connection law

<!-- CLAIMS: C-001 -->
Let $G=\mathrm{SU}(2,2)$ and $H$ its Dirac $\mathrm{SL}(2,\mathbb C)$ subgroup. On a patch, use a matrix $U(x)\in G$ to represent the coset $G/H$, so $Uh^{-1}$ with $h\in H$ gives the same coset. Write $\mathcal C$ for a full $G$ connection in the plus-connection derivative convention. For a local $g(x)\in G$ take
$$
\mathcal C'=g\mathcal Cg^{-1}-(dg)g^{-1},
\qquad U'=gUh^{-1}.
$$
Here $d$ is the exterior derivative and $h(x)$ is the residual change of coset representative. Define the dressed connection $\widehat{\mathcal C}=U^{-1}\mathcal C U+U^{-1}dU$. Substitution cancels the term containing $dg$ between the two summands and gives
$$
\widehat{\mathcal C}'=h\,\widehat{\mathcal C}\,h^{-1}-(dh)h^{-1}.
$$
The computation uses the usual dressing transformation and the exact project witnesses use full-group and residual transformations with nonzero derivatives (DS-G27). [Fournel, François, Lazzarini, and Masson](https://arxiv.org/abs/1212.6702).

## Constraint and spinor matter

<!-- CLAIMS: C-002 -->
Impose that $\widehat{\mathcal C}$ take values in the ten-dimensional Cartan subalgebra built from the six spin Lorentz generators and one four-vector combination of the extra blocks. This restricted subspace is preserved by $H$ conjugation, and $(dh)h^{-1}$ lies in the spin Lorentz algebra. The Lorentz-projected curvature action of the constrained Cartan branch can therefore be expressed in these dressed variables with a local $G$ redundancy in the unreduced variables. A choice $U=I_4$ on the patch recovers the restricted variables, with $I_4$ the four-by-four identity (DS-G19, DS-G27).

<!-- CLAIMS: C-003 -->
For a Dirac field $\Psi$ transforming as $\Psi'=g\Psi$, the dressed field $\chi=U^{-1}\Psi$ transforms as $\chi'=h\chi$. In the block basis of the Hermitian form $J=\begin{pmatrix}0&I_2\\I_2&0\end{pmatrix}$, a Lie-algebra matrix has diagonal blocks $a$ and $-a^\dagger$. The Lorentz projection $\Pi_H$ keeps diagonal blocks $a_0$ and $-a_0^\dagger$ with $a_0=a-\operatorname{tr}(a)I_2/2$ and sets off-diagonal blocks to zero. Here $\dagger$ denotes conjugate transpose. The block formula commutes with conjugation by $H$, since the upper block changes by similarity. It also leaves $(dh)h^{-1}$ unchanged. Thus $\Omega=\Pi_H\widehat{\mathcal C}$ obeys the spin connection law and $(d+\Omega)\chi$ transforms by $h$. The compact dark connection may still act separately on the adjoint label (DS-G28).

<!-- CLAIMS: C-004 -->
This construction prescribes the Cartan constraint and preserves the same local constrained dynamics under a change of representatives. It leaves a dynamical vacuum-selection mechanism, the fate of the unconstrained fields, global bundle conditions, and quantization **NOT COMPUTED**.
