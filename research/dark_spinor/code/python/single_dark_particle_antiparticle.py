#!/usr/bin/env python3
"""Rest spin projection and equilibrium occupancy for one Dirac field."""
from itertools import product

from lord_audit import add, matmul, scale
from lord_spin_curvature import gamma_matrices
from noncompact_gauge import adjoint
from model_checks import transpose

BASIS = ([[1], [0]], [[0], [1]])
EPS = [[0, 1], [-1, 0]]
PAULI = ([[0, 1], [1, 0]], [[0, -1j], [1j, 0]], [[1, 0], [0, -1]])


def spin_projection():
    g0, g1, g2, g3 = gamma_matrices()
    g5 = scale(1j, matmul(matmul(g0, g1), matmul(g2, g3)))
    assert matmul(matmul(g0, g5), g0) == scale(-1, g5)
    for a, b in product(range(2), repeat=2):
        xi, zeta = BASIS[a], BASIS[b]
        eta = matmul(EPS, zeta)  # Real basis vectors used for the spin labels.
        u, v = xi + xi, eta + scale(-1, eta)
        assert matmul(g0, u) == u
        assert matmul(g0, v) == scale(-1, v)
        vbar = matmul(adjoint(v), g0)
        assert matmul(vbar, u) == [[0]]
        assert matmul(vbar, matmul(scale(1j, g5), u)) == [[2j*EPS[a][b]]]
    assert all(add(matmul(transpose(axis), EPS), matmul(EPS, axis))
               == [[0, 0], [0, 0]] for axis in PAULI)
    print("DS-G25 one-field particle–antiparticle pseudoscalar creates a neutral rest-frame spin singlet: PASS")


def chemical_potential():
    # Integer exact witnesses for E≥0 and either sign of the single chemical potential.
    for energy, mu in product(range(7), range(-8, 9)):
        p = int(mu > energy)
        a = int(-mu > energy)
        assert p*a == 0
    # Symbolic implication of both inequalities: their left minus right sides sum to -2 E.
    p_coeffs = (1, -1)
    a_coeffs = (-1, -1)
    assert tuple(a+b for a,b in zip(p_coeffs,a_coeffs)) == (0, -2)
    print("DS-G26 a single charge chemical potential cannot populate both zero-temperature Fermi seas: PASS")


if __name__ == "__main__":
    spin_projection()
    chemical_potential()
