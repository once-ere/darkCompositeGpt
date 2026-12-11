#!/usr/bin/env python3
# Compare linear equations on first derivatives of right-handed Weyl spinors
# in flat spacetime.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/lord_bw_jets.py
# Compare stdout with results/lord_bw_jets_python.txt.
"""Exact flat-frame jet comparison of Weyl BW, divergence and cyclic tensor maps."""
from fractions import Fraction
from itertools import product

from lord_audit import comm, matmul, scale
from lord_spin_curvature import gamma_matrices

I = range(4)
W = range(2)
ETA = (1, -1, -1, -1)


# Reduce the supplied columns over the rationals. Count pivots to obtain the
# exact real dimension of the image.
def rank(columns):
    pivots = {}
    for column in columns:
        vector = [Fraction(x) for x in column]
        for i in range(len(vector)):
            coefficient = vector[i]
            if not coefficient:
                continue
            if i not in pivots:
                pivots[i] = [x / coefficient for x in vector]
                break
            vector = [x - coefficient * y for x, y in zip(vector, pivots[i])]
    return len(pivots)


# Lower the vector indices before forming the Clifford commutators and
# extract the right-handed two-component block.
def bivector_pairs(gamma):
    charge = scale(1j, matmul(gamma[2], gamma[0]))
    low = [scale(factor, g) for factor, g in zip(ETA, gamma)]
    matrices = {}
    for a, b in product(I, repeat=2):
        c_biv = matmul(charge, scale(0.5, comm(low[a], low[b])))
        matrices[a, b] = [[c_biv[i + 2][j + 2] for j in W] for i in W]
    return matrices


# A symmetric spinor component is labeled by the count of indices equal to
# one. Sum those components to construct its real tensor representative.
def tensor_basis(pairs, spin_rank, ones, weight):
    components = {}
    for slots in product(I, repeat=spin_rank):
        total = 0j
        for indices in product(W, repeat=spin_rank):
            if sum(indices) == ones:
                term = weight * pairs[slots[:2]][indices[0]][indices[1]]
                if spin_rank == 4:
                    term *= pairs[slots[2:]][indices[2]][indices[3]]
                total += term
        assert total.real.is_integer()
        components[slots] = int(total.real)
    return components


# A first derivative is labeled by its derivative direction, spinor
# component, and real or imaginary part. For each basis derivative build
# columns for the three linear maps.
def jet_maps(spin_rank, gamma, tensors):
    bw, divergence, cyclic = [], [], []
    for derivative, count, phase in product(I, range(spin_rank + 1), (1, 1j)):
        entries = []
        for dotted, *other in product(W, repeat=spin_rank):
            value = phase * sum(gamma[derivative][dotted][a + 2]
                                for a in W if a + sum(other) == count)
            entries.extend((int(value.real), int(value.imag)))
        bw.append(entries)
        field = tensors[count, phase]
        divergence.append([ETA[derivative] * field[(derivative, *rest)]
                           for rest in product(I, repeat=spin_rank - 1)])
        curl = []
        for a, b, c in product(I, repeat=3):
            for tail in product(I, repeat=spin_rank - 2):
                curl.append(int(a == derivative) * field[b, c, *tail]
                            + int(b == derivative) * field[c, a, *tail]
                            + int(c == derivative) * field[a, b, *tail])
        cyclic.append(curl)
    return bw, divergence, cyclic


def main():
    gamma = gamma_matrices()
    pairs = bivector_pairs(gamma)
    for spin_rank in (2, 4):
        tensors = {(n, i): tensor_basis(pairs, spin_rank, n, i)
                   for n, i in product(range(spin_rank + 1), (1, 1j))}
        assert rank([list(values.values()) for values in tensors.values()]) == 2 * (spin_rank + 1)
        if spin_rank == 4:
            for values in tensors.values():
                for a, b, c, d in product(I, repeat=4):
                    assert values[a, b, c, d] == values[c, d, a, b]
                    assert values[a, b, c, d] + values[b, c, a, d] + values[c, a, b, d] == 0
                for b, d in product(I, repeat=2):
                    assert sum(ETA[a] * values[a, b, a, d] for a in I) == 0
        # Equality of row-space dimensions before and after stacking the
        # linear maps tests equality of kernels.
        bw, div, cyc = jet_maps(spin_rank, gamma, tensors)
        if spin_rank == 4:
            total = [a + b + c for a, b, c in zip(bw, div, cyc)]
            assert [rank(m) for m in (bw, div, cyc, total)] == [16, 16, 16, 16]
            print("L-D48 spin-two Weyl BW, divergence and cyclic jet kernels all agree: PASS")
        else:
            together = [a + b for a, b in zip(div, cyc)]
            total = [a + b for a, b in zip(bw, together)]
            assert [rank(m) for m in (bw, div, cyc, together, total)] == [8, 4, 4, 8, 8]
            print("L-D49 spin-one BW jet kernel equals divergence and closure together: PASS")


if __name__ == "__main__":
    main()
