#!/usr/bin/env python3
"""Exact frame-change, affine transformation and torsion checks for Lord."""
from fractions import Fraction
from itertools import product

I = range(4)


def check_frame_bracket():
    # d'_0=(1,-(1+t)s), d'_1=(0,1+t) in t,x coordinate components.
    # Putting s=t or s=x gives two determinant-one shears.
    for shear_gradient, shear in (((1, 0), 2), ((0, 1), 5)):
        d0p = (1, -3 * shear)
        d1p = (0, 3)
        # Entries are partial_t, partial_x of each x component at t=2.
        grad_d0p_x = (-shear - 3 * shear_gradient[0], -3 * shear_gradient[1])
        grad_d1p_x = (1, 0)
        direct_x = sum(d0p[k] * grad_d1p_x[k] - d1p[k] * grad_d0p_x[k]
                       for k in range(2))
        direct_coeff = Fraction(direct_x, d1p[1])
        old_coeff = Fraction(1, 3)
        curl = -sum(d1p[k] * shear_gradient[k] for k in range(2))
        assert direct_coeff == old_coeff - curl
        assert (direct_coeff == old_coeff) == (shear_gradient[1] == 0)
    print("L-D37 unit-determinant shear and curl term in the frame bracket: PASS")


def check_affine_transform():
    # y^1=x^1+(x^0)^2, with remaining coordinates fixed. Evaluate at x^0=2.
    g = [[int(a == b) + 4 * int((a, b) == (1, 0)) for b in I] for a in I]
    h = [[int(a == b) - 4 * int((a, b) == (1, 0)) for b in I] for a in I]

    def dg(rho, eta, beta):
        return 2 * int((rho, eta, beta) == (1, 0, 0))

    def dh(alpha, mu, beta):
        return -2 * int((alpha, mu, beta) == (1, 0, 0))

    def gamma(field, derivative, out):
        return (field + 2 * derivative - out) * (out + 1)

    def new_gamma(mu, nu, rho):
        return sum(h[beta][nu] * (
            sum(h[alpha][mu] * gamma(alpha, beta, k) * g[rho][k]
                for alpha, k in product(I, repeat=2))
            + sum(g[rho][alpha] * dh(alpha, mu, beta) for alpha in I)
        ) for beta in I)

    v = (2, 3, 5, 7)
    v_new = [sum(g[rho][eta] * v[eta] for eta in I) for rho in I]
    for nu, rho in product(I, repeat=2):
        derivative_new = sum(h[beta][nu] * dg(rho, eta, beta) * v[eta]
                             for beta, eta in product(I, repeat=2))
        actual = derivative_new + sum(new_gamma(mu, nu, rho) * v_new[mu] for mu in I)
        expected = sum(h[beta][nu] * g[rho][k] * gamma(a, beta, k) * v[a]
                       for beta, k, a in product(I, repeat=3))
        assert actual == expected
    for mu, nu, rho in product(I, repeat=3):
        transformed_t = sum(h[alpha][mu] * h[beta][nu] * g[rho][k]
                            * (gamma(alpha, beta, k) - gamma(beta, alpha, k))
                            for alpha, beta, k in product(I, repeat=3))
        assert new_gamma(mu, nu, rho) - new_gamma(nu, mu, rho) == transformed_t
    print("L-D38 affine connection and torsion law under a nonlinear coordinate shear: PASS")


if __name__ == "__main__":
    check_frame_bracket()
    check_affine_transform()
