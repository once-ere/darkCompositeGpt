#!/usr/bin/env python3
# Run from research/dark_spinor in Terminal:
#   python3 -B code/python/cartan_dressing_covariance.py
# Compare stdout with results/cartan_dressing_covariance_python.txt.
"""Exact local SU(2,2) compensator and projected-spinor covariance witnesses."""
from lord_audit import add, blocks, comm, matmul, scale, sub, trace
from lord_spin_curvature import gamma_matrices
from noncompact_gauge import adjoint

ZERO = [[0, 0], [0, 0]]
ONE = [[1, 0], [0, 1]]
I4 = blocks(ONE, ZERO, ZERO, ONE)


def multiply(*matrices):
    result = matrices[0]
    for matrix in matrices[1:]:
        result = matmul(result, matrix)
    return result


# Take the upper-left block of the linearized connection, subtract its
# trace, and lift it back into the two conjugate Lorentz spin blocks.
def infinitesimal_projection(matrix):
    a = [row[:2] for row in matrix[:2]]
    a = sub(a, scale(trace(a) / 2, ONE))
    return blocks(a, ZERO, ZERO, scale(-1, adjoint(a)))


def main():
    gamma = gamma_matrices()
    hermitian = gamma[0]

    # Use the preserved block Hermitian form to invert polynomial group
    # matrices without numerical elimination.
    def inverse(matrix):
        return multiply(hermitian, adjoint(matrix), hermitian)

    big_rate = blocks(ZERO, scale(1j, ONE), ZERO, ZERO)
    small_rate = blocks(ZERO, ZERO, [[1j, 1], [-1, 2j]], ZERO)
    two_rate = [[0, 1+1j], [0, 0]]
    spin_rate = blocks(two_rate, ZERO, ZERO, scale(-1, adjoint(two_rate)))
    big = add(I4, scale(2, big_rate))
    small = add(I4, scale(3, small_rate))
    spin = add(I4, scale(-1, spin_rate))
    for transform in (big, small, spin):
        assert multiply(inverse(transform), transform) == I4

    # A Cartan connection component with both Lorentz and tetrad terms.
    lorentz = scale(0.25, comm(gamma[0], gamma[2]))
    translation = scale(0.5j, gamma[1])
    dressed = add(lorentz, translation)
    raw = sub(multiply(small, dressed, inverse(small)), multiply(small_rate, inverse(small)))
    prime = sub(multiply(big, raw, inverse(big)), multiply(big_rate, inverse(big)))
    comp = multiply(big, small, inverse(spin))
    dinvspin = scale(-1, multiply(inverse(spin), spin_rate, inverse(spin)))
    dcomp = add(add(multiply(big_rate, small, inverse(spin)),
                    multiply(big, small_rate, inverse(spin))),
                multiply(big, small, dinvspin))
    after = add(multiply(inverse(comp), prime, comp), multiply(inverse(comp), dcomp))
    right = sub(multiply(spin, dressed, inverse(spin)), multiply(spin_rate, inverse(spin)))
    assert after == right
    assert after != dressed
    # Compare the fully transformed, dressed connection with the Lorentz-
    # only connection law, including the local derivative contribution.
    print("DS-G27 full local compensator transformation leaves only the expected Lorentz connection law: PASS")

    projected = infinitesimal_projection(dressed)
    projected_after = infinitesimal_projection(after)
    assert projected == lorentz
    assert projected_after == sub(multiply(spin, projected, inverse(spin)),
                                  multiply(spin_rate, inverse(spin)))
    chi = [[1], [2], [1j], [3-1j]]
    slope = [[-1j], [0], [2], [1]]
    transformed_slope = add(matmul(spin_rate, chi), matmul(spin, slope))
    covariant = add(slope, matmul(projected, chi))
    covariant_after = add(transformed_slope, multiply(projected_after, spin, chi))
    assert covariant_after == matmul(spin, covariant)
    print("DS-G28 Lorentz projection removes the tetrad generator from the spin derivative and preserves covariance: PASS")


if __name__ == "__main__":
    main()
