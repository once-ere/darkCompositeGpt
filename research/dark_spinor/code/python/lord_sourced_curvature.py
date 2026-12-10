#!/usr/bin/env python3
"""Trace and reconstruct Lord's sourced Weyl tensor in his index convention."""
from fractions import Fraction
from itertools import product

from lord_bw_jets import I, ETA, bivector_pairs, tensor_basis
from lord_spin_curvature import gamma_matrices

SLOTS = tuple(product(I, repeat=4))


def metric(a, b):
    return ETA[a] if a == b else 0


def kulkarni(a, b, c, d, j):
    return (metric(a, c) * j[b][d] - metric(b, c) * j[a][d]
            + metric(b, d) * j[a][c] - metric(a, d) * j[b][c])


def printed(a, b, c, d, j):
    return (metric(a, c) * j[b][d] - metric(b, c) * j[a][d]
            + metric(b, d) * j[a][c] - metric(b, d) * j[b][c])


def ricci_lord(curvature, a, b):
    return sum(ETA[r] * curvature[r, a, b, r] for r in I)


def main():
    q = Fraction(2)
    source = [[1 + a + b + 2 * a * b for b in I] for a in I]
    trace = sum(ETA[a] * source[a][a] for a in I)
    assert trace != 0
    # A nonzero real Weyl tensor from a symmetric chiral spinor basis.
    pair = bivector_pairs(gamma_matrices())
    free = tensor_basis(pair, 4, 1, 1j)
    assert any(free.values())
    full = {ix: free[ix] + q * kulkarni(*ix, source) for ix in SLOTS}
    wrong = {ix: free[ix] + q * printed(*ix, source) for ix in SLOTS}
    assert any(wrong[a, b, c, d] != -wrong[a, b, d, c] for a, b, c, d in SLOTS)
    assert all(full[a, b, c, d] == -full[a, b, d, c] for a, b, c, d in SLOTS)
    rescaled_ricci = [[ricci_lord(full, a, b) for b in I] for a in I]
    for a, b in product(I, repeat=2):
        assert rescaled_ricci[a][b] == -q * (2 * source[a][b] + metric(a, b) * trace)
    print("L-D52 corrected source tensor preserves curvature symmetries and yields (5-22): PASS")

    curvature = {ix: q * full[ix] / 2 for ix in SLOTS}
    ricci = [[ricci_lord(curvature, a, b) for b in I] for a in I]
    scalar = sum(ETA[a] * ricci[a][a] for a in I)
    assert scalar == -3 * q**2 * trace
    for a, b in product(I, repeat=2):
        assert ricci[a][b] == -q**2 * (source[a][b] + metric(a, b) * trace / 2)
        einstein = ricci[a][b] - metric(a, b) * scalar / 2
        assert einstein == -q**2 * (source[a][b] - metric(a, b) * trace)

        # Standard project Ricci is the other contraction of the same
        # torsion-free four-lower curvature, using pair exchange.
        ricci_project = sum(ETA[r] * curvature[r, a, r, b] for r in I)
        assert ricci_project == -ricci[a][b]
    for a, b, c, d in SLOTS:
        identity = metric(a, c) * metric(b, d) - metric(a, d) * metric(b, c)
        weyl = curvature[a, b, c, d] + kulkarni(a, b, c, d, ricci) / 2 - scalar * identity / 6
        assert 2 * weyl / q == free[a, b, c, d]
    print("L-D53 trace reversal, project Ricci sign and Weyl subtraction agree with (5-23), (5-24), (5-28) and (5-29): PASS")


def derivative_checks():
    def third(a, b, i, j, k):
        # First metric derivatives vanish at this normal-coordinate point.
        # The third jet is symmetric in the field slots and derivative slots.
        return (a + b + 1)**2 * (i + j + k + 1) + (a*b + 1) * (i*j + j*k + k*i)

    def dr(a, b, c, d, e):
        return Fraction(third(a, d, b, c, e) + third(b, c, a, d, e)
                        - third(b, d, a, c, e) - third(a, c, b, d, e), 2)

    def d_ricci(a, b, derivative):
        return sum(ETA[r] * dr(r, a, b, r, derivative) for r in I)

    observed = False
    for nu, rho, sigma in product(I, repeat=3):
        left = sum(ETA[mu] * dr(mu, nu, rho, sigma, mu) for mu in I)
        right = d_ricci(rho, nu, sigma) - d_ricci(sigma, nu, rho)
        assert left == right
        observed |= bool(left)
    assert observed
    print("L-D54 first curvature jets satisfy Lord's contracted Bianchi sign (5-26): PASS")

    def stress_jet(a, b, derivative):
        return int(a == b == 0 and derivative == 1) + 2 * int(a == b == 2 and derivative == 0)

    def trace_jet(derivative):
        return sum(ETA[r] * stress_jet(r, r, derivative) for r in I)

    def source_jet(a, b, derivative):
        return stress_jet(a, b, derivative) - metric(a, b) * Fraction(trace_jet(derivative), 3)

    def source_trace_jet(derivative):
        return sum(ETA[r] * source_jet(r, r, derivative) for r in I)

    def curvature_ricci_jet(a, b, derivative):
        return -source_jet(a, b, derivative) - metric(a, b) * source_trace_jet(derivative) / 2

    nonzero_curl = False
    for nu in I:
        assert sum(ETA[mu] * source_jet(mu, nu, mu) for mu in I) == source_trace_jet(nu)
    for nu, rho, sigma in product(I, repeat=3):
        div_b = 2 * (curvature_ricci_jet(rho, nu, sigma) - curvature_ricci_jet(sigma, nu, rho))
        div_source_term = sum(ETA[mu] * kulkarni(mu, nu, rho, sigma, [
            [source_jet(a, b, mu) for b in I] for a in I
        ]) for mu in I)
        want = source_jet(sigma, nu, rho) - source_jet(rho, nu, sigma)
        assert div_b - div_source_term == want
        nonzero_curl |= bool(want)
    assert nonzero_curl
    print("L-D55 trace-reversed conservation and source curl agree with (5-25) and (5-27): PASS")


if __name__ == "__main__":
    main()
    derivative_checks()
