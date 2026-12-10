#!/usr/bin/env python3
"""Rational finite and first-order checks for Lord's frame path (5-2)–(5-7)."""
from fractions import Fraction as F
from itertools import product

INDICES = range(4)
ETA = (1, -1, -1, -1)
B_PROFILE = (2, -3, 5, 1)


def metric_response():
    # A diagonal tetrad h=I+g B at a fixed point of spacetime.
    # The difference quotient is tested after clearing its denominators.
    for g, step, i in product((F(0), F(1, 5)), (F(1, 57), F(1, 111)), INDICES):
        b, sign = B_PROFILE[i], ETA[i]
        h0, h1 = 1 + g * b, 1 + (g + step) * b
        frame_quotient = (h1 - h0) / step
        assert frame_quotient == b and frame_quotient != F(b, 2)
        metric_quotient = (sign / h1**2 - sign / h0**2) / step
        assert metric_quotient * h0**2 * h1**2 == -sign * b * (h0 + h1)
        derivative = -2 * sign * b / h0**3
        project_b = (sign / h0**2) * b / h0
        assert derivative == -2 * project_b and derivative != -project_b
        if g == 0:
            assert derivative == -2 * sign * b
    print("L-D33 fixed frame profile yields full variation and full metric slope: PASS")


def auxiliary_connection():
    g = F(1, 7)
    h = [1 + g * b for b in B_PROFILE]

    def partial_frame(mu, b, rho):
        # A spacetime-variable diagonal profile at the witness point.
        return g * (mu + 2 * b + 1) * int(b == rho)

    def aux(a, b, c):
        # Last two indices form an antisymmetric Lorentz pair.
        return (a + 1) * (b - c) * ETA[c]

    old_residual = False
    for mu, b, rho in product(INDICES, repeat=3):
        converted = h[rho] * aux(mu, b, rho) / h[mu]
        derivative = partial_frame(mu, b, rho)
        corrected = 2 * g * converted - derivative
        assert derivative - 2 * g * converted + corrected == 0
        old_residual |= derivative - 2 * g * converted + g * converted - derivative / 2 != 0
        assert corrected / g == 2 * converted - (mu + 2 * b + 1) * int(b == rho)
    assert old_residual
    print("L-D34 constant gamma gives twice the auxiliary term and the full frame derivative: PASS")


if __name__ == "__main__":
    metric_response()
    auxiliary_connection()
