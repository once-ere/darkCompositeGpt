#!/usr/bin/env python3
"""Exact dual-index, Clifford metric, and covector projection witnesses."""
from fractions import Fraction
from itertools import product

from lord_audit import add, comm, matmul, scale, trace
from lord_spin_curvature import gamma_matrices
from model_checks import transpose


def vector_duality():
    c = [[1, 2], [-3, 4]]
    upper, lower = [[2], [5]], [[7, 11]]
    d_up, d_low = [[-3], [1]], [[2, -1]]
    # C in this witness has row=e, column=b for C_{ba}^e.
    upper_cov = add(d_up, matmul(c, upper))
    lower_cov = add(d_low, scale(-1, matmul(lower, c)))
    assert add(matmul(lower_cov, upper), matmul(lower, upper_cov)) == add(
        matmul(d_low, upper), matmul(lower, d_up)
    )
    assert matmul(lower, matmul(c, upper)) != [[0]]
    print("L-D41 upper and lower frame derivatives give the ordinary derivative of their contraction: PASS")


def clifford_metric():
    gamma = gamma_matrices()
    eta = (1, -1, -1, -1)
    low = [scale(sign, g) for sign, g in zip(eta, gamma)]
    # Nonconstant spin similarity: at the witness point d gamma=[K,gamma].
    k = scale(0.25, comm(gamma[1], gamma[2]))
    dg = [comm(k, g) for g in low]
    spin_conn = scale(0.25, comm(gamma[0], gamma[3]))
    connection = [
        [trace(matmul(add(dg[b], scale(-1, comm(spin_conn, low[b]))), gamma[e])) / 4
         for e in range(4)] for b in range(4)
    ]
    for b, e in product(range(4), repeat=2):
        assert eta[e] * connection[b][e] == -eta[b] * connection[e][b]
        want = add(
            add(matmul(dg[b], low[e]), matmul(low[e], dg[b])),
            add(matmul(low[b], dg[e]), matmul(dg[e], low[b])),
        )
        assert want == [[0] * 4 for _ in range(4)]
    ordered_derivative = add(matmul(dg[0], low[1]), matmul(low[0], dg[1]))
    assert ordered_derivative != [[0] * 4 for _ in range(4)]
    print("L-D42 metric skew-symmetry holds; a stronger printed derivative-product assertion fails: PASS")


def reference_covector():
    h = [[1, 2, 0, 0], [0, 1, 0, 0], [0, 0, 1, 3], [0, 0, 0, 2]]
    e = [[1, -2, 0, 0], [0, 1, 0, 0], [0, 0, 1, Fraction(-3, 2)],
         [0, 0, 0, Fraction(1, 2)]]
    vector = [[2], [3], [5], [7]]
    covector = [[11], [13], [17], [19]]
    # h_{a mu}: frame lower components are h v; upper frame components
    # are mapped from upper coordinate components with inverse transpose.
    cov_frame = matmul(h, covector)
    vec_frame = matmul(transpose(e), vector)
    assert matmul(e, cov_frame) == covector
    assert matmul(transpose(cov_frame), vec_frame) == matmul(transpose(covector), vector)
    print("L-D43 covector projection (4-35) preserves the upper-lower pairing: PASS")


if __name__ == "__main__":
    vector_duality()
    clifford_metric()
    reference_covector()
