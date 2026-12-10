#!/usr/bin/env python3
"""Exact Cartan reduction inside the Dirac SU(2,2) representation."""
from itertools import combinations, permutations, product
from fractions import Fraction as F

from lord_audit import add, blocks, comm, matmul, scale
from lord_bw_jets import rank
from lord_spin_curvature import gamma_matrices
from noncompact_gauge import adjoint

I = range(4)
ETA = (1, -1, -1, -1)
PAIRS = tuple(combinations(I, 2))
TRIPLES = tuple(combinations(I, 3))


def epsilon(*indices):
    if len(set(indices)) != len(indices):
        return 0
    return (-1)**sum(a > b for j, a in enumerate(indices) for b in indices[j+1:])


def algebra():
    gamma = gamma_matrices()
    gram = gamma[0]
    lorentz = [[scale(0.25, comm(a, b)) for b in gamma] for a in gamma]
    for kappa in (-1, 1):
        vector = []
        for g in gamma:
            vector.append([[0.5j * entry * (1 if a < 2 else kappa)
                            for entry in row] for a, row in enumerate(g)])
        for a in I:
            assert add(matmul(adjoint(vector[a]), gram), matmul(gram, vector[a])) == scale(0, gram)
        for a, b in product(I, repeat=2):
            assert comm(vector[a], vector[b]) == scale(-kappa, lorentz[a][b])
            for c in I:
                expected = add(scale(ETA[b] * (b == c), vector[a]),
                               scale(-ETA[a] * (a == c), vector[b]))
                assert comm(lorentz[a][b], vector[c]) == expected
    print("DS-G19 both Cartan subalgebras close with the predicted tetrad bracket inside SU(2,2): PASS")


def torsion_equation():
    # Columns describe the 24 T^d_ij components. Rows sample epsilon_abcd e^c ∧ T^d.
    columns = []
    for d, (i, j) in product(I, PAIRS):
        columns.append([sum(epsilon(a,b,c,d) * epsilon(c,i,j,t) * epsilon(*triple,t)
                            for c, t in product(I, repeat=2))
                        for (a,b), triple in product(PAIRS, TRIPLES)])
    assert rank(columns) == 24
    print("DS-G20 projected curvature variation imposes zero torsion for an invertible coframe: PASS")


def action_reduction():
    # R^{ab}(e_i,e_j) in a diagonal sectional-curvature test family.
    r = {(a,b): F((a+2)*(b+3), 7) for a,b in PAIRS}

    def value(a,b):
        return r[tuple(sorted((a,b)))]

    ricci_scalar = 2*sum(r.values())
    for kappa in (-1, 1):
        ell = F(3)
        shift = kappa / ell**2
        # Each orientation sign cancels the wedge orientation in this coframe.
        contractions = [(value(a,b),value(c,d)) for a,b,c,d in permutations(I)]
        full = sum((rab-shift)*(rcd-shift) for rab,rcd in contractions)
        euler = sum(rab*rcd for rab,rcd in contractions)
        assert full - euler == -4*shift*ricci_scalar + 24*shift**2
        # Coefficients with the common 1/(16 pi G_N) omitted.
        norm = 1 / (4*shift)
        cosmological = -3*shift
        assert norm * (full - euler) == -ricci_scalar - 2*cosmological
    print("DS-G21 curvature-square action gives the project Einstein term and a normalized cosmological term: PASS")


if __name__ == "__main__":
    algebra()
    torsion_equation()
    action_reduction()
