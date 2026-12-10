# A worked fixed-number spin-zero pair condensate

## Pair orbitals and a number-conserving state

<!-- CLAIMS: C-001 -->
Take $M\ge2$ distinct spatial orbitals, each with two spin states in the same chosen internal component. Let $c^\dagger_{i\uparrow},c^\dagger_{i\downarrow}$ be fermion creation operators for orbital $i=1,\ldots,M$, with $\{c_{is},c_{jt}^\dagger\}=\delta_{ij}\delta_{st}$ and $\{c_{is}^\dagger,c_{jt}^\dagger\}=0$. Here $s,t$ label the two spins, $\{A,B\}=AB+BA$ and $\delta$ is the Kronecker delta. The local pair is $P_i^\dagger=c^\dagger_{i\uparrow}c^\dagger_{i\downarrow}$. The repeated orbital gives a symmetric spatial state, while anticommutation supplies the antisymmetric spin combination. The same internal component can be one triplet direction of the contextual doublet. Work in the fully paired subspace, in which an orbital is either empty or doubly occupied. Different pair creators commute since exchanging the two bilinears exchanges four fermions (DS-G24, DS-B24).

<!-- CLAIMS: C-002 -->
For $0<N<M$ pairs, label a basis state $\lvert I\rangle$ by the subset $I$ of $N$ occupied orbitals. The normalized equal-weight state is
$$
\lvert\Psi_N\rangle=\binom MN^{-1/2}\sum_{\lvert I\rvert=N}\lvert I\rangle .
$$
The binomial coefficient counts the basis states. The pair density matrix is $\rho_{ij}=\langle\Psi_N\rvert P_i^\dagger P_j\lvert\Psi_N\rangle$. A diagonal entry counts sets with $i$ occupied. An off-diagonal entry counts sets with $j$ occupied and $i$ empty, allowing one move without a fermionic sign between pair orbitals. This gives (DS-B24)
$$
\rho_{ii}=N/M,\qquad
\rho_{ij}=\frac{N(M-N)}{M(M-1)}\quad(i\ne j).
$$

<!-- CLAIMS: C-003 -->
The uniform vector has eigenvalue $N(M-N+1)/M$. The other $M-1$ eigenvalues are $N(N-1)/(M(M-1))$. For fixed filling fraction strictly between zero and one, the first eigenvalue increases proportionally to $M$, which is the pair-density criterion for condensation. When $M=4$ and $N=2$ the eigenvalues are $3/2$ and $1/6$ with multiplicity three. In this projected orbital model the large eigenvalue diagnoses pair order, without a calculation of spatial flow or phase stiffness (DS-B24). [Yang, 1962](https://doi.org/10.1103/RevModPhys.34.694).

## Exact example of a ground state and a gap

<!-- CLAIMS: C-004 -->
Take the separable pair-transfer Hamiltonian $H=-(g_p/M)\sum_{ij}P_i^\dagger P_j$ with constant $g_p>0$ of energy dimension. For $M=4,N=2$ there are six fully paired states. In their basis the operator $\sum_{ij}P_i^\dagger P_j$ is $I_6+J_6-C_6$, where $I_6$ is identity, $J_6$ is the all-ones matrix, and $C_6$ swaps each occupied two-set with its complementary two-set. This follows from two diagonal occupations, unit matrix elements for a single pair move, and zero for transfers to a complementary set. The uniform vector has eigenvalue six. The subspace odd under $C_6$ has dimension three and eigenvalue two. The remaining even subspace has dimension two and eigenvalue zero (DS-B25).

<!-- CLAIMS: C-005 -->
Thus $\lvert\Psi_2\rangle$ has energy $-3g_p/2$ and the first excitation within the fully paired subspace has energy $-g_p/2$, giving a gap $g_p$. Breaking a pair into singly occupied orbitals is outside this spectrum. The Hamiltonian is assumed for the worked example. A microscopic value of $g_p$ from zeugon exchange and a superfluid stiffness are **NOT COMPUTED** here (DS-B25).
