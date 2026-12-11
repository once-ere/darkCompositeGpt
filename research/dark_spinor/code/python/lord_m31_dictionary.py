#!/usr/bin/env python3
# Verify the spinor-to-vector convention changes used in the M31
# calculation.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/lord_m31_dictionary.py
# Compare stdout with results/lord_m31_dictionary_python.txt.
"""Exact dyadic/Gaussian matrix witnesses for Lord and the M31 conventions."""
from itertools import product

from lord_audit import blocks, matmul, scale, trace
from lord_spin_curvature import gamma_matrices
from model_checks import transpose
from noncompact_gauge import adjoint

ONE = [[1, 0], [0, 1]]
ZERO = [[0, 0], [0, 0]]
PAULI = [ONE, [[0, 1], [1, 0]], [[0, -1j], [1j, 0]], [[1, 0], [0, -1]]]
SIGN = [1, -1, -1, -1]


# The adjugate is the transpose of the cofactor matrix. Dividing it by
# the determinant gives the inverse when the determinant is nonzero.
def cofactor(m):
    return [[m[1][1], -m[0][1]], [-m[1][0], m[0][0]]]


def three(a, b, c):
    return matmul(matmul(a, b), c)


# Build the Clifford block giving the slashed form of a real vector.
def clifford(x):
    return blocks(ZERO, x, cofactor(x), ZERO)


# Compare the two block orderings and their Lorentz transformations with the
# same numerical spin element.
def main():
    gamma = gamma_matrices()
    swap = gamma[0]
    gamma5 = scale(1j, three(matmul(gamma[0], gamma[1]), gamma[2], gamma[3]))
    charge_conj = scale(1j, matmul(gamma[2], gamma[0]))
    assert three(swap, gamma5, swap) == scale(-1, gamma5)
    assert three(swap, charge_conj, swap) == scale(-1, charge_conj)
    singlet = matmul(charge_conj, gamma5)
    assert three(swap, singlet, swap) == singlet

    unipotent = matmul([[1, 1+1j], [0, 1]], [[1, 0], [2-1j, 1]])
    boost = [[2, 0], [0, 0.5]]
    rotation = [[0, 1], [-1, 0]]
    for s in (unipotent, boost, rotation):
        assert matmul(s, cofactor(s)) == ONE
        inv_dual = adjoint(cofactor(s))
        lord = blocks(s, ZERO, ZERO, inv_dual)
        ll = blocks(inv_dual, ZERO, ZERO, s)
        ll_inverse = blocks(adjoint(s), ZERO, ZERO, cofactor(s))
        assert three(swap, lord, swap) == ll
        for n in range(4):
            assert three(swap, clifford(PAULI[n]), swap) == scale(SIGN[n], gamma[n])
            transformed_vector = three(s, PAULI[n], adjoint(s))
            assert three(ll, scale(SIGN[n], gamma[n]), ll_inverse) == three(
                swap, clifford(transformed_vector), swap)
        for a, n in product(range(4), repeat=2):
            coefficient = trace(matmul(PAULI[a], three(s, PAULI[n], adjoint(s)))) / 2
            assert trace(matmul(PAULI[n], three(adjoint(s), PAULI[a], s))) / 2 == coefficient
    print("L-S08 M31 block permutation, Lorentz covariance and singlet congruence: PASS")

    eps = scale(1j, PAULI[2])
    b = [[2+1j, 3], [1j, 4-1j]]
    v = rotation
    encoded = matmul(scale(-1, eps), transpose(b))
    for s in (unipotent, boost, rotation):
        moved = three(v, b, cofactor(s))
        assert matmul(scale(-1, eps), transpose(moved)) == three(s, encoded, transpose(v))
    assert all(three(scale(-1, ONE), t, scale(-1, ONE)) == t for t in PAULI[1:])
    assert blocks(scale(-1, ONE), ZERO, ZERO, scale(-1, ONE)) == scale(-1, matmul(swap, swap))
    print("L-S09 super-loop Weyl action agrees with right-handed block and compact adjoint center acts trivially: PASS")


if __name__ == "__main__":
    main()
