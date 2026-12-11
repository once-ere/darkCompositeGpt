#!/usr/bin/env python3
# Run from research/dark_spinor in Terminal:
#   python3 -B code/python/lord_spin_curvature.py
# Compare stdout with results/lord_spin_curvature_python.txt.
"""Compare Lord's spin curvature with a compatible affine curvature."""

from itertools import product
from lord_audit import add, blocks, comm, matmul, scale, sub

I4 = range(4)
SIGN = (1, -1, -1, -1)
ZERO = [[0] * 4 for _ in I4]


def gamma_matrices():
    zero = [[0, 0], [0, 0]]
    identity = [[1, 0], [0, 1]]
    sigma = ([[0, 1], [1, 0]], [[0, -1j], [1j, 0]], [[1, 0], [0, -1]])
    return [blocks(zero, identity, identity, zero)] + [
        blocks(zero, s, scale(-1, s), zero) for s in sigma
    ]


def main():
    gamma = gamma_matrices()
    gamma_lower = [scale(sign, g) for sign, g in zip(SIGN, gamma)]
    biv = [[scale(0.5, comm(a, b)) for b in gamma] for a in gamma]

    # Specify an affine connection with antisymmetric lowered Lorentz slots
    # and nonzero coordinate derivatives.
    def affine_lower(a, m, b):
        return (a - b) * (a + b + m + 1) * (m + 1)

    def affine_slope(a, m, b, n):
        return (a - b) * ((a + b + 1) * n - m)

    def raise_last(a, m, b):
        return affine_lower(a, m, b) * SIGN[b]

    # Contract each ordered pair of Lorentz slots with the Clifford
    # bivector. The factor in this ordered sum fixes the curvature
    # normalization.
    def spin_lift(coefficient):
        result = ZERO
        for a, b in product(I4, repeat=2):
            result = add(result, scale(coefficient(a, b) / 4, biv[a][b]))
        return result

    spin = [spin_lift(lambda a, b: affine_lower(a, m, b)) for m in I4]
    spin_slope = [
        [spin_lift(lambda a, b: affine_slope(a, m, b, n)) for m in I4] for n in I4
    ]
    psi = [[1], [2], [3], [4]]
    psi_slope = [[[5 - n - j] for j in I4] for n in I4]
    first = [sub(psi_slope[m], matmul(spin[m], psi)) for m in I4]

    # The first derivative is a spinor with an extra covariant coordinate
    # index. Apply both the spin and affine connections to it.
    def second(mu, nu):
        # The test spinor is affine in x and has zero second partial derivatives.
        return sub(
            sub(scale(-1, matmul(spin_slope[mu][nu], psi)),
                matmul(spin[nu], psi_slope[mu])),
            add(matmul(spin[mu], first[nu]), [
                [sum(raise_last(nu, mu, k) * first[k][j][0] for k in I4)]
                for j in I4
            ]),
        )

    for m, a in product(I4, repeat=2):
        predicted = ZERO
        for b in I4:
            predicted = sub(predicted, scale(raise_last(a, m, b), gamma_lower[b]))
        assert comm(spin[m], gamma_lower[a]) == predicted

    nonzero_curvature = nonzero_torsion = False
    for mu, nu in product(I4, repeat=2):
        field_strength = add(sub(spin_slope[nu][mu], spin_slope[mu][nu]),
                             comm(spin[mu], spin[nu]))

        def curvature_lower(a, b):
            return affine_slope(a, mu, b, nu) - affine_slope(a, nu, b, mu) + sum(
                raise_last(a, mu, k) * affine_lower(k, nu, b)
                - raise_last(a, nu, k) * affine_lower(k, mu, b) for k in I4
            )

        right = spin_lift(curvature_lower)
        assert field_strength == right
        nonzero_curvature |= field_strength != ZERO
        torsion = [[sum(
            (raise_last(mu, nu, k) - raise_last(nu, mu, k)) * first[k][j][0]
            for k in I4
        )] for j in I4]
        nonzero_torsion |= any(entry[0] != 0 for entry in torsion)
        assert sub(second(mu, nu), second(nu, mu)) == add(
            matmul(right, psi), torsion
        )
    assert nonzero_curvature and nonzero_torsion
    print("L-D31 compatible spin curvature has quarter ordered sum; printed half doubles it: PASS")
    print("L-D32 rank-one spinor commutator includes the same Lord torsion term: PASS")


if __name__ == "__main__":
    main()
