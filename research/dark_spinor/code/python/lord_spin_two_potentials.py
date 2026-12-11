#!/usr/bin/env python3
# Run from research/dark_spinor in Terminal:
#   python3 -B code/python/lord_spin_two_potentials.py
# Compare stdout with results/lord_spin_two_potentials_python.txt.
"""Check Lord's torsion-free curvature and the weak spin-two potential."""
from fractions import Fraction as F
from itertools import product

I = range(4)


def first(x, a, b):
    return (x + 2)**2 * (a + 1) + (x + a + 1) * (b + 1)**2


def h1(x, a, b):
    return -first(x, a, b) - first(x, b, a)


def h2(x, y, a, b):
    return (a + b + 1)**2 * (x*y + 1) + (a*b + 3) * (x + y + 2)**3


def lower_b(a, b, c):
    return F(h1(b, a, c) + h1(a, b, c) - h1(c, a, b), 2)


# Use a controlled metric and symmetric tensor jet to compare the terms
# introduced by the change of connection in the weak spin-two potential.
def change_of_potential():
    def aux(nu, mu, rho):
        return (lower_b(mu, nu, rho) + first(nu, mu, rho)) / 2

    discrepancy = False
    for nu, mu, rho in product(I, repeat=3):
        assert aux(nu, mu, rho) == -aux(nu, rho, mu)
        curl = h1(rho, mu, nu) - h1(mu, rho, nu)
        gauge = F(first(nu, rho, mu) - first(nu, mu, rho), 2)
        assert curl == -4 * aux(nu, mu, rho) - 2 * gauge
        discrepancy |= curl != 2 * aux(nu, mu, rho) + gauge
    assert discrepancy
    print("L-D58 torsion-free weak spin-two potential agrees with -4a - 2dC and differs from printed (5-16): PASS")


def rescaled_curvature():
    q = F(2, 7)
    diag = (F(2), F(-3), F(-5), F(-7))
    up = tuple(1 / x for x in diag)

    def gamma(a, b, c):
        return q * up[c] * lower_b(a, b, c)

    # Build the shifted connection separately from the Levi-Civita
    # connection so their commutator contributions can be compared.
    def gamma_prime(x, a, b, c):
        inverse_prime = -q * up[c] * sum(up[k] * h1(x, c, k) * lower_b(a, b, k) for k in I)
        lower_prime = F(h2(x, b, a, c) + h2(x, a, b, c) - h2(x, c, a, b), 2)
        return q * (inverse_prime + up[c] * lower_prime)

    def second_covector_at_origin(a, b, c, output):
        # Coefficient for a covector with constant components v_j=delta_{j,output}.
        return -gamma_prime(c, a, b, output) + sum(
            gamma(a, c, k) * gamma(k, b, output) + gamma(b, c, k) * gamma(a, k, output)
            for k in I)

    def raised_b(a, b, c):
        return up[c] * lower_b(a, b, c)

    nonzero_quadratic = False
    for mu, nu, rho, sigma in product(I, repeat=4):
        assert gamma(mu, nu, rho) == gamma(nu, mu, rho)
        assert diag[sigma] * gamma(mu, nu, sigma) == q * lower_b(mu, nu, sigma)
        bracket = (second_covector_at_origin(rho, nu, mu, sigma)
                   - second_covector_at_origin(rho, mu, nu, sigma))
        quadratic = sum(raised_b(rho, mu, k) * raised_b(k, nu, sigma)
                        - raised_b(rho, nu, k) * raised_b(k, mu, sigma) for k in I)
        nonzero_quadratic |= bool(quadratic)
        assert 2 * bracket / q == 2 * (
            (gamma_prime(nu, rho, mu, sigma) - gamma_prime(mu, rho, nu, sigma)) / q
            + q * quadratic)
    assert nonzero_quadratic
    assert all(q * h1(a, b, c) == diag[c] * gamma(b, a, c) + diag[b] * gamma(c, a, b)
               for a, b, c in product(I, repeat=3))
    print("L-D57 metric compatibility and the covector commutator give the finite formulas (5-11)–(5-14): PASS")


if __name__ == "__main__":
    rescaled_curvature()
    change_of_potential()
