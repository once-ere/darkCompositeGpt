#!/usr/bin/env python3
"""Independent exact matrix witnesses for Lord's Section 4 coefficients.

Run with python3 -B research/dark_spinor/code/python/lord_audit.py.
All matrix entries are Gaussian integers or exact dyadic rationals.
"""

from model_checks import matmul, transpose


def scale(factor, matrix):
    return [[factor * entry for entry in row] for row in matrix]


def add(left, right):
    return [[a + b for a, b in zip(row_a, row_b)]
            for row_a, row_b in zip(left, right)]


def sub(left, right):
    return add(left, scale(-1, right))


def comm(left, right):
    return sub(matmul(left, right), matmul(right, left))


def blocks(a, b, c, d):
    return [row_a + row_b for row_a, row_b in zip(a, b)] + [
        row_c + row_d for row_c, row_d in zip(c, d)
    ]


def trace(matrix):
    return sum(matrix[i][i] for i in range(len(matrix)))


def main():
    zero2 = [[0, 0], [0, 0]]
    zero4 = [[0] * 4 for _ in range(4)]
    identity2 = [[1, 0], [0, 1]]
    identity4 = blocks(identity2, zero2, zero2, identity2)
    pauli = [[[0, 1], [1, 0]], [[0, -1j], [1j, 0]], [[1, 0], [0, -1]]]
    upper = [blocks(zero2, identity2, identity2, zero2)]
    upper.extend(blocks(zero2, sigma, scale(-1, sigma), zero2) for sigma in pauli)
    lower = [upper[0], *(scale(-1, g) for g in upper[1:])]

    # A unit upper-triangular two-spinor gives S_D=1+xN_D, N_D squared=0.
    # At x=2 use the Dirac lift and a nonzero original spin connection.
    nilpotent = [[0, 1], [0, 0]]
    nd = blocks(nilpotent, zero2, zero2, scale(-1, transpose(nilpotent)))
    assert matmul(nd, nd) == zero4
    s = add(identity4, scale(2, nd))
    s_inv = sub(identity4, scale(2, nd))
    assert matmul(s, s_inv) == identity4
    connection = scale(0.5, comm(upper[0], upper[1]))
    homogeneous = matmul(matmul(s, connection), s_inv)
    inhomogeneous = matmul(nd, s_inv)
    expected = scale(-1, matmul(s, connection))
    as_printed = sub(nd, matmul(sub(homogeneous, inhomogeneous), s))
    corrected = sub(nd, matmul(add(homogeneous, inhomogeneous), s))
    assert sub(as_printed, expected) == scale(2, nd)
    assert sub(corrected, expected) == zero4
    print("L-D06 printed sign leaves a nonzero 2 dS residual: PASS")
    print("L-D07 corrected sign gives a zero covariance residual: PASS")

    for c in range(4):
        for d in range(4):
            bivector = scale(0.5, comm(upper[c], upper[d]))
            for b in range(4):
                expected = scale(2, sub(scale(d == b, upper[c]), scale(c == b, upper[d])))
                assert comm(bivector, lower[b]) == expected
    print("L-D10 all Clifford bivector commutators: PASS")

    # For an antisymmetric unit basis coefficient, both ordered terms in
    # Lord's Eq. (4-15) give half of Gamma. Their sum is gamma^{ij} at g=1.
    for i in range(4):
        for j in range(i + 1, 4):
            gamma_conn = scale(0.5, comm(upper[i], upper[j]))
            for b in range(4):
                expected = scale(2, sub(scale(b == i, upper[j]), scale(b == j, upper[i])))
                assert scale(-1, comm(gamma_conn, lower[b])) == expected
                for d in range(4):
                    g_lower = scale(0.5, comm(lower[b], lower[d]))
                    coefficient = -trace(matmul(g_lower, gamma_conn)) / 4
                    assert coefficient == int((b, d) == (i, j)) - int((b, d) == (j, i))
    print("L-D11 ordered sum gives 2 g a and the inverse trace gives -1/(4 g): PASS")

    # A local spin rotation produces an admissible derivative of gamma_1.
    rate = scale(0.25, comm(upper[1], upper[2]))
    derivative = comm(rate, lower[1])
    coefficient = trace(matmul(derivative, upper[2]))
    assert derivative == lower[2]
    assert coefficient / 4 == 1 and coefficient / 2 == 2
    print("L-D12 local spin rotation distinguishes quarter trace from half trace: PASS")


if __name__ == "__main__":
    main()
