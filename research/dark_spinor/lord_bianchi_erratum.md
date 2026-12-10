# Lord’s torsionful Bianchi identities

## Conventions

<!-- CLAIMS: C-001 -->
Use commuting coordinate derivatives $\partial_\mu$ in four dimensions. Let $\Gamma_{\rho\mu}{}^\sigma$ be an affine connection with the covector field slot $\rho$ first. Its covector derivative is $(D_\mu v)_\rho=\partial_\mu v_\rho-\Gamma_{\rho\mu}{}^\sigma v_\sigma$. Write $T_{\mu\nu}{}^\sigma=\Gamma_{\mu\nu}{}^\sigma-\Gamma_{\nu\mu}{}^\sigma$ for Lord’s torsion. Repeated indices run from 0 through 3. Write $\sum_{\rm cyc}$ for the sum over $(\lambda,\mu,\nu)$, $(\mu,\nu,\lambda)$, and $(\nu,\lambda,\mu)$.

<!-- CLAIMS: C-002 -->
Let $A_\mu$ be the matrix with entries $(A_\mu)_\rho{}^\sigma=-\Gamma_{\rho\mu}{}^\sigma$. Its curvature matrix $R_{\mu\nu}$ has entries $R_{\mu\nu\rho}{}^\sigma$ and equals $\partial_\mu A_\nu-\partial_\nu A_\mu+[A_\mu,A_\nu]$. The bracket of two matrices or operators is $[X,Y]=XY-YX$. This identifies the curvature in Lord’s Eq. (4-46) (L-D30, L-D35).

## Operator Jacobi and differential identity

<!-- CLAIMS: C-003 -->
Apply the Jacobi identity to the operators $\partial_\lambda+A_\lambda$ on covectors. Their nested cyclic commutator gives
$$
\sum_{\rm cyc}\big(\partial_\lambda R_{\mu\nu}+[A_\lambda,R_{\mu\nu}]\big)=0 .
$$
The outer operator acts on the covector produced by the inner bracket with the two labels of that bracket held fixed. This is the operator identity of (4-49) (L-D35).

<!-- CLAIMS: C-004 -->
The tensor derivative $D_\lambda R_{\mu\nu}$ adds $-\Gamma_{\mu\lambda}{}^\alpha R_{\alpha\nu}-\Gamma_{\nu\lambda}{}^\alpha R_{\mu\alpha}$ for the first two slots. In the cyclic sum these terms combine into the torsion coefficient. This gives the sign printed in (4-50) (L-D35).
$$
\sum_{\rm cyc}D_\lambda R_{\mu\nu\rho}{}^\sigma
=-\sum_{\rm cyc}T_{\lambda\mu}{}^\alpha R_{\nu\alpha\rho}{}^\sigma .
$$

## Algebraic identity and correction

<!-- CLAIMS: C-005 -->
Cyclically sum the curvature in its first three slots. The derivative terms give $\sum_{\rm cyc}\partial_\lambda T_{\mu\nu}{}^\sigma$. The quadratic connection terms give $\sum_{\rm cyc}\Gamma_{\alpha\lambda}{}^\sigma T_{\mu\nu}{}^\alpha$. These give the first two terms of the tensor derivative of $T_{\mu\nu}{}^\sigma$. The connection terms on its two lower slots sum to $\sum_{\rm cyc}T_{\lambda\mu}{}^\alpha T_{\alpha\nu}{}^\sigma$ within that derivative. Moving these terms to the curvature identity yields (L-D36)
$$
\sum_{\rm cyc}R_{\lambda\mu\nu}{}^\sigma
=\sum_{\rm cyc}\left(D_\lambda T_{\mu\nu}{}^\sigma
 +T_{\lambda\mu}{}^\alpha T_{\nu\alpha}{}^\sigma\right).
$$
Both signs on the right are reversed relative to the printing of (4-51), using Lord’s torsion and curvature definitions. The checks use nonzero cyclic curvature so they distinguish the two overall signs (L-D36).
