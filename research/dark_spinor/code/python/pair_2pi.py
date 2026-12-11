#!/usr/bin/env python3
# Check the reduced two-particle-irreducible pairing functional on simple
# Nambu matrices.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/pair_2pi.py
# Compare stdout with results/pair_2pi_python.txt.
"""Directional 2PI variation and stationary potential in the separable shell."""
from cmath import log as complex_log
from math import asinh, hypot, isclose, log, pi, sinh
from lord_audit import add, matmul, scale, trace


def determinant(g):
    return g[0][0] * g[1][1] - g[0][1] * g[1][0]


# The two-by-two matrix inverse is the adjugate divided by the determinant.
def inverse(g):
    return scale(1 / determinant(g), [[g[1][1], -g[0][1]], [-g[1][0], g[0][0]]])


# Sum the trace and log determinant over retained frequency samples. The
# pairing interaction couples the anomalous sums.
def value(samples, inverse_free, weights, lam):
    plus = sum(w * g[0][1] for w, g in zip(weights, samples))
    minus = sum(w * g[1][0] for w, g in zip(weights, samples))
    return sum(w * (complex_log(determinant(g)) - trace(matmul(a, g)))
               for w, a, g in zip(weights, inverse_free, samples)) - lam * plus * minus


# Check the matrix variation by directional finite differences and compare
# the stationary solution with the auxiliary-field gap.
def main():
    samples = ([[2, 0.3j], [0.1 + 0.2j, 1]], [[1.2, 0.4j], [-0.1j, 0.8]])
    directions = ([[0.3, -0.1j], [0.5, -0.4]], [[-0.2, 0.7], [0.1j, 0.2]])
    inverse_free = ([[1j - 1, 0], [0, 1j + 1]], [[2j - 1, 0], [0, 2j + 1]])
    weights = (0.5, 1.5)
    lam = 0.17
    plus = sum(w * g[0][1] for w, g in zip(weights, samples))
    minus = sum(w * g[1][0] for w, g in zip(weights, samples))
    sigma = [[0, -lam * plus], [-lam * minus, 0]]
    expected = sum(w * trace(matmul(add(add(inverse(g), scale(-1, a)), sigma), h))
                   for w, g, a, h in zip(weights, samples, inverse_free, directions))
    step = 1e-6
    left = [add(g, scale(-step, h)) for g, h in zip(samples, directions)]
    right = [add(g, scale(step, h)) for g, h in zip(samples, directions)]
    finite_difference = (value(right, inverse_free, weights, lam)
                         - value(left, inverse_free, weights, lam)) / (2 * step)
    assert abs(expected - finite_difference) < 1e-8
    print("DS-B20 bilocal Nambu functional variation gives the Dyson equation: PASS")

    lam = 5 / (2 * pi**2) * (4 * pi / 30) * log(5)
    x = 1 / sinh(1 / lam)
    pair = x * asinh(1 / x)
    trace_log = -(hypot(1, x) - 1 + x * pair)
    cjt = trace_log + 2 * x * pair - lam * pair**2
    hs = trace_log + x**2 / lam
    assert isclose(x, lam * pair)
    assert isclose(cjt, hs, abs_tol=1e-14)
    assert cjt < 0
    print("DS-B21 reduced 2PI stationary gap and potential agree with HS: PASS")
    print(f"x={x:.12f}; pair={pair:.12f}; omega2pi={cjt:.12f}")


if __name__ == "__main__":
    main()
