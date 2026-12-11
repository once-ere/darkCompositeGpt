#!/usr/bin/env python3
# Check a finite pairing example with exact rational matrix entries.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/finite_pair_condensate.py
# Compare stdout with results/finite_pair_condensate_python.txt.
"""Exact pair density and spectrum of an illustrative number-conserving model."""
from fractions import Fraction as F
from itertools import combinations, product

from lord_audit import add, matmul, scale, trace
from lord_bw_jets import rank


# Represent a paired occupation state by the set of its occupied orbitals,
# excluding more than one pair per orbital.
def states(orbitals, pairs):
    return [frozenset(occupied) for occupied in combinations(range(orbitals), pairs)]


def move(occupied, create, annihilate):
    if annihilate not in occupied:
        return None
    left = occupied - {annihilate}
    return None if create in left else left | {create}


# Apply pair annihilation and creation to each occupied state, then contract
# with the uniformly weighted state to obtain the pair density matrix.
def density():
    for orbitals in range(2, 9):
        for pairs in range(1, orbitals):
            basis = states(orbitals, pairs)
            matrix = [[F(sum(move(occ, a, b) is not None for occ in basis), len(basis))
                       for b in range(orbitals)] for a in range(orbitals)]
            dia = F(pairs, orbitals)
            off = F(pairs * (orbitals - pairs), orbitals * (orbitals - 1))
            assert all(matrix[a][b] == (dia if a == b else off)
                       for a, b in product(range(orbitals), repeat=2))
            assert sum(matrix[0]) == F(pairs * (orbitals - pairs + 1), orbitals)
    print("DS-B24 exact pair density: M=4 N=2 gives eigenvalues 3/2 and 1/6 (multiplicity 3): PASS")


# Identify the spectrum using an annihilating polynomial. The ranks of
# shifted matrices give the eigenvalue multiplicities.
def spectrum():
    basis = states(4, 2)
    pair_operator = [[sum(move(occ, a, b) == target for a, b in product(range(4), repeat=2))
                      for occ in basis] for target in basis]
    unit = [[int(a == b) for b in range(6)] for a in range(6)]
    p = pair_operator
    assert rank(p) == 4
    assert rank(add(p, scale(-6, unit))) == 5
    assert rank(add(p, scale(-2, unit))) == 3
    assert trace(p) == 12
    assert matmul(matmul(p, add(p, scale(-6, unit))), add(p, scale(-2, unit))) == scale(0, unit)
    print("DS-B25 exact fully paired H/g spectrum: -3/2 (1), -1/2 (3), 0 (2); first gap g: PASS")


if __name__ == "__main__":
    density()
    spectrum()
