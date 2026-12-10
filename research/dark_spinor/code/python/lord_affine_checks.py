#!/usr/bin/env python3
"""Exact rational witnesses for Lord's metric split and covector commutator."""

from fractions import Fraction
from itertools import product

INDICES = range(4)


def metric_split():
    # Prescribe all symmetric first derivatives of a Lorentz metric at one point.
    def dg(a, b, derivative):
        return (a + 1) * (b + 1) - derivative * (a + b + 1)

    def levi(a, b, c):
        return Fraction(dg(a, c, b) + dg(b, c, a) - dg(a, b, c), 2)

    def lowered(a, b, c):
        return levi(a, b, c) + (a - c) * (b + 1)

    def torsion(a, b, c):
        return lowered(a, b, c) - lowered(b, a, c)

    for a, b, c in product(INDICES, repeat=3):
        assert dg(a, c, b) == lowered(a, b, c) + lowered(c, b, a)
        sym = (lowered(a, b, c) + lowered(b, a, c)) / 2
        assert sym == levi(a, b, c) + (torsion(b, c, a) + torsion(a, c, b)) / 2
        assert torsion(a, b, c) == -torsion(b, a, c)
    assert torsion(0, 1, 0) == -1
    print("L-D29 compatible affine split and Lord torsion under (4-43)-(4-44): PASS")


def covector_commutator():
    origin = (0, 0, 0, 0)

    def gamma(a, b, c, point):
        # First lower index is the vector slot, second is the derivative slot.
        return (a + b + 1) * (b - c) + sum(
            (a + c + 1 - (b + 1) * k) * point[k] for k in INDICES
        )

    def covector(c, point):
        return (c + 1) + (c + 2) * point[0] * point[1] + sum(
            (c - k) * point[k] for k in INDICES
        )

    def slope(evaluate, axis):
        right = tuple(1 if i == axis else 0 for i in INDICES)
        left = tuple(-v for v in right)
        # The test fields have degree at most three. A four-point stencil is exact.
        far_right = tuple(2 * v for v in right)
        far_left = tuple(2 * v for v in left)
        return Fraction(
            8 * (evaluate(right) - evaluate(left)) - evaluate(far_right) + evaluate(far_left),
            12,
        )

    def first(a, b, point):
        slope_v = (a - b) + (a + 2) * (
            point[1] * (b == 0) + point[0] * (b == 1)
        )
        return slope_v - sum(gamma(a, b, c, point) * covector(c, point) for c in INDICES)

    def second(a, b, c):
        return slope(lambda point: first(a, b, point), c) - sum(
            gamma(a, c, k, origin) * first(k, b, origin)
            + gamma(b, c, k, origin) * first(a, k, origin)
            for k in INDICES
        )

    def curvature(mu, nu, rho, sigma):
        return (
            slope(lambda point: gamma(rho, mu, sigma, point), nu)
            - slope(lambda point: gamma(rho, nu, sigma, point), mu)
            + sum(
                gamma(rho, mu, k, origin) * gamma(k, nu, sigma, origin)
                - gamma(rho, nu, k, origin) * gamma(k, mu, sigma, origin)
                for k in INDICES
            )
        )

    found_torsion = found_curvature = False
    for mu, nu, rho in product(INDICES, repeat=3):
        commutator = second(rho, nu, mu) - second(rho, mu, nu)
        curved = sum(curvature(mu, nu, rho, k) * covector(k, origin) for k in INDICES)
        torsional = sum(
            (gamma(mu, nu, k, origin) - gamma(nu, mu, k, origin)) * first(rho, k, origin)
            for k in INDICES
        )
        found_torsion |= bool(torsional)
        found_curvature |= bool(curved)
        assert commutator == curved + torsional
    assert found_torsion and found_curvature
    print("L-D30 rank-two differentiation recovers (4-45)-(4-46) with nonzero curvature and torsion: PASS")


if __name__ == "__main__":
    metric_split()
    covector_commutator()
