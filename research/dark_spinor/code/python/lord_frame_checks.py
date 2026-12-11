#!/usr/bin/env python3
# Run from research/dark_spinor in Terminal:
#   python3 -B code/python/lord_frame_checks.py
# Compare stdout with results/lord_frame_checks_python.txt.
"""Exact independent witness for Lord's frame formulas at one point.

The frame is diagonal with entries (1, 1+t, 1, 1), evaluated at t=2.
The frame connection vanishes in this witness. No numerical solver is used.
"""
from fractions import Fraction as F
from itertools import product


def main():
    indices = range(4)
    h = tuple(map(F, (1, 3, 1, 1)))
    eta = (1, -1, -1, -1)
    metric_up = [sign * v*v for sign, v in zip(eta, h)]
    metric_down = [1 / v for v in metric_up]
    assert [v*w for v, w in zip(metric_up, metric_down)] == [1]*4
    assert [v*v*w for v, w in zip(h, metric_down)] == list(eta)

    def derivative_h(a, b):
        return F(a == 0 and b == 1)

    # Differentiate the diagonal frame coefficient in the coordinate basis.
    # Converting the other index with the inverse frame fixes which row of
    # the affine connection is selected.
    def affine(rho, mu, a):
        return -derivative_h(a, rho) / h[rho] if rho == mu else F(0)

    for a, b, rho in product(indices, repeat=3):
        derivative = derivative_h(a, b) if b == rho else F(0)
        assert derivative + affine(rho, b, a)*h[b] == 0
    printed = affine(1, 1, 0) * h[1]
    assert printed == -1
    print("L-D13 metric and inverse frame relations: PASS")
    print("L-D14 printed row index leaves a nonzero residual; corrected row gives zero: PASS")

    v = (3, 5, 7, 11)
    # Frame derivatives of four arbitrary affine test functions at t=2.
    slopes = ((1, 2, 0, 1), (2, 0, 3, 1), (0, 1, 1, 1), (0, 2, 0, 0))
    for a, rho in product(indices, repeat=2):
        d_frame_v = h[a] * slopes[rho][a]
        d_coordinate_component = h[rho]*d_frame_v + derivative_h(a, rho)*v[rho]
        correction = sum(affine(rho, mu, a)*h[mu]*v[mu] for mu in indices)
        assert d_coordinate_component + correction == h[rho]*d_frame_v
    print("L-D15 corrected covariant derivative preserves the frame-to-coordinate projection: PASS")

    # Calculate the commutator of the two frame derivatives before
    # projecting its coordinate components back to the frame.
    def bracket(a, b, c):
        return (derivative_h(a,b)*int(b==c) - derivative_h(b,a)*int(a==c))/h[c]

    assert bracket(0, 1, 1) == F(1,3)
    for mu, nu, rho in product(indices, repeat=3):
        projected = bracket(mu, nu, rho)*h[rho]/(h[mu]*h[nu])
        derivative_1 = -derivative_h(mu, nu)/(h[mu]*h[nu]**2)*int(nu==rho)
        derivative_2 = -derivative_h(nu, mu)/(h[nu]*h[mu]**2)*int(mu==rho)
        assert projected + h[rho]*(derivative_1-derivative_2) == 0
    print("L-D16 noncommuting frame and commuting coordinate derivatives: PASS")


if __name__ == "__main__":
    main()
