#!/usr/bin/env python3
"""Integer witnesses for Lord's torsionful cyclic curvature identities."""
from functools import lru_cache
from itertools import product
from random import Random

I = range(4)


def cyclic(a, b, c):
    return ((a, b, c), (b, c, a), (c, a, b))


# Fix exact, nonsymmetric connection jets at the origin. No random sampling
# is needed to reproduce the witness.
generator = Random(549)
CONNECTION = {key: generator.randrange(-5, 6) for key in product(I, repeat=3)}
SLOPE = {key: generator.randrange(-5, 6) for key in product(I, repeat=4)}


def connection(a, b, c):
    return CONNECTION[a, b, c]


def slope(a, b, c, d):
    return SLOPE[a, b, c, d]


@lru_cache(maxsize=None)
def curvature(mu, nu, a, b):
    return slope(a, mu, b, nu) - slope(a, nu, b, mu) + sum(
        connection(a, mu, k) * connection(k, nu, b)
        - connection(a, nu, k) * connection(k, mu, b) for k in I
    )


def curvature_slope(mu, nu, a, b, d):
    # The connection is affine in the coordinates, so its second slopes vanish.
    return sum(
        slope(a, mu, k, d) * connection(k, nu, b)
        + connection(a, mu, k) * slope(k, nu, b, d)
        - slope(a, nu, k, d) * connection(k, mu, b)
        - connection(a, nu, k) * slope(k, mu, b, d)
        for k in I
    )


def torsion(a, b, c):
    return connection(a, b, c) - connection(b, a, c)


def derivative_torsion(lam, mu, nu, out):
    return slope(mu, nu, out, lam) - slope(nu, mu, out, lam) + sum(
        connection(k, lam, out) * torsion(mu, nu, k)
        - connection(mu, lam, k) * torsion(k, nu, out)
        - connection(nu, lam, k) * torsion(mu, k, out) for k in I
    )


def operator_derivative_curvature(lam, mu, nu, a, b):
    # d_lam R + [A_lam,R] with A_lam acting on the covector slot.
    return curvature_slope(mu, nu, a, b, lam) + sum(
        -connection(a, lam, k) * curvature(mu, nu, k, b)
        + connection(k, lam, b) * curvature(mu, nu, a, k) for k in I
    )


def derivative_curvature(lam, mu, nu, a, b):
    return operator_derivative_curvature(lam, mu, nu, a, b) - sum(
        connection(mu, lam, k) * curvature(k, nu, a, b)
        + connection(nu, lam, k) * curvature(mu, k, a, b) for k in I
    )


def main():
    differential_nonzero = False
    algebraic_nonzero = False
    for lam, mu, nu, a, b in product(I, repeat=5):
        cyc = cyclic(lam, mu, nu)
        assert sum(operator_derivative_curvature(i, j, k, a, b) for i, j, k in cyc) == 0
        left = sum(derivative_curvature(i, j, k, a, b) for i, j, k in cyc)
        right = -sum(torsion(i, j, m) * curvature(k, m, a, b)
                     for i, j, k in cyc for m in I)
        assert left == right
        differential_nonzero |= left != 0

    for lam, mu, nu, out in product(I, repeat=4):
        cyc = cyclic(lam, mu, nu)
        left = sum(curvature(i, j, k, out) for i, j, k in cyc)
        right = sum(derivative_torsion(i, j, k, out)
                    + sum(torsion(i, j, m) * torsion(k, m, out) for m in I)
                    for i, j, k in cyc)
        assert left == right
        algebraic_nonzero |= left != 0

    assert differential_nonzero and algebraic_nonzero
    print("L-D35 operator Jacobi cyclic sum gives zero; tensor Bianchi has the printed sign: PASS")
    print("L-D36 algebraic Bianchi has the opposite overall sign to (4-51): PASS")


if __name__ == "__main__":
    main()
