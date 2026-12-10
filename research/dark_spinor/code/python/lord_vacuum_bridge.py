#!/usr/bin/env python3
"""Compare Lord's real-coordinate massive equation and the vacuum tensor bridge."""
from itertools import product

from lord_audit import scale, add, blocks, matmul, sub
from lord_bw_jets import bivector_pairs, tensor_basis
from lord_spin_curvature import gamma_matrices
from lord_sourced_curvature import I, ETA, SLOTS, ricci_lord, kulkarni


def dirac_equation():
    gamma = gamma_matrices()
    zero2 = [[0, 0], [0, 0]]
    one2 = [[1, 0], [0, 1]]
    one4 = blocks(one2, zero2, zero2, one2)
    zero4 = scale(0, one4)
    # Different real timelike and spacelike covectors.
    for p in ((5, 0, 0, 3), (2, 1, 4, -3)):
        slash = zero4
        for component, matrix in zip(p, gamma):
            slash = add(slash, scale(component, matrix))
        p2 = sum(s * x*x for s, x in zip(ETA, p))
        for m in (2, 4):
            lord = scale(-1j, slash)
            assert matmul(sub(lord, scale(m, one4)), add(lord, scale(m, one4))) == scale(
                -p2 - m*m, one4)
            assert matmul(sub(slash, scale(m, one4)), add(slash, scale(m, one4))) == scale(
                p2 - m*m, one4)
    at_rest = [[1], [0], [1], [0]]
    m = 3
    assert matmul(sub(scale(m, gamma[0]), scale(m, one4)), at_rest) == scale(0, at_rest)
    assert matmul(sub(scale(-1j*m, gamma[0]), scale(m, one4)), at_rest) != scale(0, at_rest)
    print("L-D59 with real coordinates Lord's printed mass term gives p^2=-m_L^2; project equation gives p^2=m_d^2: PASS")


def exterior_derivative():
    def jet(mu, nu, rho):
        # Partial_rho partial_nu V_mu, symmetric in derivative labels.
        return (mu + 1)**2 * (nu + rho + 3)**2 + nu*rho

    def connection(a, b, c):
        return (a + b + 2) * (c + 1)

    def potential(a, b):
        return (a + 2) * (b + 1)**2

    def field(a, b):
        return potential(b, a) - potential(a, b)

    def covariant_field(a, b, c):
        return jet(b, a, c) - jet(a, b, c) - sum(
            connection(a, c, k) * field(k, b) + connection(b, c, k) * field(a, k) for k in I)

    assert any(field(a, b) for a, b in product(I, repeat=2))
    assert any(covariant_field(a, b, c) != jet(b, a, c) - jet(a, b, c)
               for a, b, c in product(I, repeat=3))
    for a, b, c in product(I, repeat=3):
        assert covariant_field(a, b, c) + covariant_field(b, c, a) + covariant_field(c, a, b) == 0
    print("L-D60 torsion-free cyclic derivative of the exterior curvature vanishes as in (5-9)–(5-10): PASS")


def vacuum_trace():
    bivectors = bivector_pairs(gamma_matrices())
    weyl = tensor_basis(bivectors, 4, 2, 1j)
    assert any(weyl.values())
    source = [[1+a+b for b in I] for a in I]
    other = {ix: weyl[ix] + kulkarni(*ix, source) for ix in SLOTS}
    assert all(ricci_lord(weyl, a, b) == 0 for a, b in product(I, repeat=2))
    assert any(ricci_lord(other, a, b) for a, b in product(I, repeat=2))
    assert all(other[a,b,c,d] == -other[a,b,d,c] and other[a,b,c,d] == other[c,d,a,b] and
               other[a,b,c,d] + other[b,c,a,d] + other[c,a,b,d] == 0 for a,b,c,d in SLOTS)
    # Curvature-symmetry checks therefore cannot by themselves impose vacuum.
    print("L-D61 the Weyl tensor is Ricci free; the other algebraic curvature symmetries allow a nonzero Ricci part: PASS")


if __name__ == "__main__":
    dirac_equation()
    exterior_derivative()
    vacuum_trace()
