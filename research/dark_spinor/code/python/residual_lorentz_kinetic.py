#!/usr/bin/env python3
# Run from research/dark_spinor in Terminal:
#   python3 -B code/python/residual_lorentz_kinetic.py
# Compare stdout with results/residual_lorentz_kinetic_python.txt.
"""Exact invariants on the residual SU(2,2)/SL(2,C) tangent complement."""
from itertools import combinations_with_replacement, product

from lord_audit import add, blocks, comm, matmul, scale, trace
from lord_bw_jets import rank
from model_checks import transpose
from noncompact_gauge import adjoint

I = range(9)
ONE = [[1, 0], [0, 1]]
ZERO = [[0, 0], [0, 0]]
ETA = (1, -1, -1, -1)
PAULI = [ONE, [[0, 1], [1, 0]], [[0, -1j], [1j, 0]], [[1, 0], [0, -1]]]


def upper(m):
    return blocks(ZERO, scale(1j, m), ZERO, ZERO)


def lower(m):
    return blocks(ZERO, ZERO, scale(1j, m), ZERO)


def combine(coefficients, states):
    result = scale(0, states[0])
    for coefficient, state in zip(coefficients, states):
        result = add(result, scale(coefficient, state))
    return result


# Represent the two off-diagonal Lorentz-vector copies and the diagonal
# grading singlet in an explicit real basis.
def carrier_actions():
    up = [upper(s) for s in PAULI]
    down = [lower(scale(sign, s)) for sign, s in zip(ETA, PAULI)]
    grade = blocks(ONE, ZERO, ZERO, scale(-1, ONE))
    hermitian = blocks(ZERO, ONE, ONE, ZERO)
    for basis in (grade, *up, *down):
        assert trace(basis) == 0
        assert add(matmul(adjoint(basis), hermitian), matmul(hermitian, basis)) == scale(0, basis)

    for generator in [*PAULI[1:], *(scale(-1j, s) for s in PAULI[1:])]:
        spin = blocks(generator, ZERO, ZERO, scale(-1, adjoint(generator)))
        velocity = [add(matmul(generator, s), matmul(s, adjoint(generator))) for s in PAULI]
        matrix = [[int((trace(matmul(s, ds)) / 2).real) for ds in velocity] for s in PAULI]
        assert comm(spin, grade) == scale(0, grade)
        for states in (up, down):
            for state, coefficients in zip(states, transpose(matrix)):
                assert comm(spin, state) == combine(coefficients, states)
        action = [[0] * 9 for _ in I]
        for i, j in product(range(4), repeat=2):
            action[i + 1][j + 1] = matrix[i][j]
            action[i + 5][j + 5] = matrix[i][j]
        yield action


# Test the infinitesimal invariance equation for a general symmetric form.
# The allowed vector block factors into a two-copy Gram matrix times the
# Lorentz metric.
def kinetic_invariance(actions):
    variables = list(combinations_with_replacement(I, 2))

    def insertion(action, gram, i, j):
        return sum(action[k][i] * gram[k][j] + gram[i][k] * action[k][j] for k in I)

    columns = []
    for a, b in variables:
        gram = [[int((min(i, j), max(i, j)) == (a, b)) for j in I] for i in I]
        columns.append([insertion(action, gram, i, j) for action in actions for i, j in variables])
    assert len(variables) - rank(columns) == 4

    def general_gram(a, b, c, d):
        coeffs = [[b, c], [c, d]]
        rows = [[0] * 9 for _ in I]
        rows[0][0] = a
        for i, j, mu in product(range(2), range(2), range(4)):
            rows[1 + 4*i + mu][1 + 4*j + mu] = coeffs[i][j] * ETA[mu]
        return rows

    for n in range(4):
        gram = general_gram(*(int(j == n) for j in range(4)))
        assert all(insertion(action, gram, i, j) == 0
                   for action in actions for i, j in variables)
    # A purely off-diagonal copy coupling has both signs even with zero diagonal copies.
    gram = general_gram(1, 0, 2, 0)
    assert gram[1][5] == 2 and gram[2][6] == -2
    print("DS-G18 residual invariant symmetric forms are the singlet norm plus a two-copy Gram matrix times Minkowski metric: PASS")


if __name__ == "__main__":
    actions = list(carrier_actions())
    assert len(actions) == 6
    assert actions[2][1][4] == 2 and actions[2][4][1] == 2
    print("DS-G17 both off-diagonal complements transform as real Lorentz vectors; the grading is scalar: PASS")
    kinetic_invariance(actions)
