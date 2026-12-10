# Tree-level zeugon annihilation at threshold

## Amplitude and Ward identities

<!-- CLAIMS: C-001 -->
Use the broken compact $\mathrm{SU}(2)_d$ theory with charged $\mathcal Z^\pm$ of mass $m_Z$ and a massless residual gauge boson $A^3$. Opposite zeugon charges can annihilate to $A^3A^3$ even when an elementary zeugon cannot decay. Use signature $(+---)$ and calculate the threshold amplitude with transverse final $A^3$ polarizations. In unitary gauge its tree diagrams are two charged-vector exchanges and the contact vertex inherited from the same Yang–Mills term. The adjoint radial scalar has no tree coupling to two $A^3$ vectors in the model considered (DS-G07, DS-G31).

<!-- CLAIMS: C-002 -->
Let $\eta_{ab}$ denote the Minkowski metric, with all Lorentz labels running from 0 to 3. For momenta $p_+,p_-,k$ all incoming, the stripped cubic vertex is
$$
V_{abc}=\eta_{ab}(p_+-p_-)_{c}+\eta_{bc}(p_--k)_a+\eta_{ca}(k-p_+)_b .
$$
For an exchange momentum $q$ the stripped propagator is $(\eta^{mn}-q^mq^n/m_Z^2)/(q^2-m_Z^2)$. The stripped amplitude is the sum of both contractions of two cubic vertices with this propagator, minus the contact tensor $2\eta_{ab}\eta_{ij}-\eta_{ai}\eta_{bj}-\eta_{aj}\eta_{bi}$, where $a,b$ label the charged vectors and $i,j$ the final bosons. An overall amplitude phase is immaterial. At threshold, substituting either final momentum for its polarization gives zero for the full amplitude. This check tests the relative sign and the longitudinal cancellation (DS-G31).

## Threshold rate and spin sectors

<!-- CLAIMS: C-003 -->
Choose the threshold rest momenta $p_\pm=(m_Z,0,0,0)$ and final momenta $k_{1,2}=(m_Z,0,0,\pm m_Z)$. Sum the squared tensor over the three spatial initial polarizations for each charged vector and the two transverse final polarizations for each massless vector. Removing the common factor $g_d^4$, the squared sum is 152. The contributions from total initial spin $S=0,1,2$ are $24,0,128$. They arise from the trace, antisymmetric and symmetric traceless parts of the initial spatial tensor, respectively (DS-G32, DS-G33).

<!-- CLAIMS: C-004 -->
With $\alpha_d=g_d^2/(4\pi)$, average by nine for the initial spin and include the identical-boson factor one half in final phase space. The resulting threshold rate for a single distinguishable opposite-charge pair is
$$
(\sigma v_{\rm rel})_{\rm thr}=\frac{(152/9)g_d^4}{64\pi m_Z^2}
=\frac{38\pi}{9}\frac{\alpha_d^2}{m_Z^2},
$$
where $\sigma$ is the cross section and $v_{\rm rel}$ the relative speed. At $\alpha_d=0.1$ the number $m_Z^2\sigma v_{\rm rel}$ is $0.132645023152$. This component agrees with the massless-vector limit of the comparable charged-vector calculation (DS-G32). [Chaffey and Tanedo, Eq. (5.8)](https://arxiv.org/pdf/1907.10217#page=12).

<!-- CLAIMS: C-005 -->
The rate is the leading plane-wave result in the specified compact sector. Coulomb enhancement, capture, other annihilation channels, and the cosmological abundance are **NOT COMPUTED** here.
