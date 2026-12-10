# Bilocal 2PI functional for the projected pairing shell

## Reference and truncation

<!-- CLAIMS: C-001 -->
Consider a translation-invariant zero-temperature one-channel pairing model. The shell has half-width $\omega_c>0$, constant paired-branch density of states $N_0$, and positive attraction $G_s$. Let $\xi\in[-\omega_c,\omega_c]$ label energy relative to the Fermi surface. Let $\nu$ be the continuous Euclidean frequency. Use a single two-component Nambu block, with a particle in the first entry and its paired hole in the second. The free inverse propagator is $G_0^{-1}(\nu,\xi)=i\nu I_2-\xi\tau_3$, where $\tau_3=\operatorname{diag}(1,-1)$.

<!-- CLAIMS: C-002 -->
The two-particle-irreducible (2PI) construction treats the two-point propagator as a variational variable. Use a trial $2\times2$ Nambu propagator $G(\nu,\xi)$ whose entries can vary independently in every frequency and shell-energy cell. In position space this retains dependence on the difference of two arguments under the translation-invariance assumption. Define the shell integration $\int_\star=N_0\int_{-\omega_c}^{\omega_c}d\xi\int d\nu/(2\pi)$, the matrix trace with this measure $\operatorname{Tr}=\int_\star\operatorname{tr}$, and anomalous integrals $\mathcal F_+=\int_\star G_{12}$ and $\mathcal F_-=\int_\star G_{21}$. In the interaction functional retain only $\Phi[G]=-G_s\mathcal F_+\mathcal F_-$. This is the anomalous separable shell truncation of the 2PI ansatz. The trace logs are vacuum-subtracted using the normal reference and can be defined on a common regulated grid before taking the continuum limit.

## Variation and gap

<!-- CLAIMS: C-003 -->
Use the fermionic 2PI sign convention
$$
\mathcal V[G]=-\operatorname{Tr}\log(-G^{-1})
+\operatorname{Tr}\log(-G_0^{-1})
-\operatorname{Tr}\big[(G_0^{-1}-G^{-1})G\big]
+\Phi[G].
$$
Variations preserve the integration measure. Differentiate the log determinant as $\delta[-\operatorname{Tr}\log(-G^{-1})]=\operatorname{Tr}(G^{-1}\delta G)$. Since $G^{-1}G=I_2$, the middle subtraction differentiates as $-\operatorname{Tr}(G_0^{-1}\delta G)$. The interaction derivative is $\operatorname{Tr}(\Sigma\,\delta G)$ with
$$
\Sigma=-G_s\begin{pmatrix}0&\mathcal F_+\\\mathcal F_-&0\end{pmatrix}.
$$
Therefore stationarity gives $G^{-1}=G_0^{-1}-\Sigma$. The checks differentiate independent Nambu matrix variations at separate grid points without using the gap equation (DS-B20).

<!-- CLAIMS: C-004 -->
On the physical branch $\mathcal F_-=\mathcal F_+^*$, choose the common phase so $\mathcal F_+=\mathcal F_-=\mathcal F$ is real and look for a nonzero stationary gap $d=G_s\mathcal F>0$. The Dyson inverse is $i\nu I_2-\xi\tau_3+d\tau_1$, where $\tau_1$ exchanges the two entries. Its off-diagonal inverse gives $G_{12}=G_{21}=d/(\nu^2+\xi^2+d^2)$. Integrating over $\nu$ gives $d/(2\sqrt{\xi^2+d^2})$, so $\mathcal F=N_0d\operatorname{arsinh}(\omega_c/d)$ and $1=N_0G_s\operatorname{arsinh}(\omega_c/d)$. This is the checked paired saddle of the reduced variational functional (DS-B21).

## Stationary thermodynamics

<!-- CLAIMS: C-005 -->
Let $x=d/\omega_c$, $\lambda=N_0G_s$, and $f=\mathcal F/(N_0\omega_c)=x\operatorname{arsinh}(1/x)$. In units of $N_0\omega_c^2$ the normal-reference-subtracted trace log is $w(x)=-(\sqrt{1+x^2}-1+x f)$. Evaluating $\mathcal V[G]$ on the one-parameter gapped Nambu propagator gives $w(x)+2xf-\lambda f^2$. The Hubbard–Stratonovich potential on that same shell is $w(x)+x^2/\lambda$. The Hubbard–Stratonovich potential minus the 2PI value on the gapped propagator is $(x-\lambda f)^2/\lambda$. The stationary values agree at $x=\lambda f$ (DS-B06, DS-B21).

<!-- CLAIMS: C-006 -->
For $\lambda=0.170766666242$ the paired solution has $x=0.005725711710$, $f=0.033529445975$, and $\mathcal V/(N_0\omega_c^2)=-0.000016391753$ relative to the normal solution. The ordinary shell benchmark thus has a lower paired stationary potential in this truncation (DS-B21).

<!-- CLAIMS: C-007 -->
The interaction functional assumes the separable anomalous term. A microscopic zeugon and residual-gauge 2PI calculation with full momentum transfer, normal self-energies, vertex corrections, and a consistent fluctuation and cosmological source calculation is **NOT COMPUTED** here.
