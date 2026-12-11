#!/usr/bin/env python3
# Check the charged-vector annihilation amplitudes with exact contractions.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/zeugon_annihilation.py
# Compare stdout with results/zeugon_annihilation_python.txt.
"""Exact charged-vector annihilation tensor at threshold."""
from fractions import Fraction
from itertools import product

ETA = (1, -1, -1, -1)
I = range(4)
P = (1, 0, 0, 0)
K1 = (1, 0, 0, 1)
K2 = (1, 0, 0, -1)


def metric(a, b):
    return ETA[a] if a == b else 0


# Use the Yang–Mills cubic tensor with all momenta incoming and the stated
# Lorentz metric.
def vertex(a, b, c, p, q, k):
    return (metric(a, b) * ETA[c] * (p[c] - q[c])
            + metric(b, c) * ETA[a] * (q[a] - k[a])
            + metric(c, a) * ETA[b] * (k[b] - p[b]))


# Connect two cubic vertices with the massive-vector numerator. Both photon
# orderings enter the total exchange amplitude.
def exchange(a, b, i, j, first, second):
    transfer = tuple(x-y for x,y in zip(P,first))
    neg_transfer = tuple(-q for q in transfer)
    neg_first = tuple(-q for q in first)
    neg_second = tuple(-q for q in second)
    transfer_squared = sum(s*q*q for s,q in zip(ETA,transfer))
    return Fraction(sum(
        vertex(a,m,i,P,neg_transfer,neg_first)
        * (metric(m,n)-transfer[m]*transfer[n])
        * vertex(n,b,j,transfer,P,neg_second)
        for m,n in product(I,repeat=2)),transfer_squared-1)


def contact(a,b,i,j):
    return 2*metric(a,b)*metric(i,j)-metric(a,i)*metric(b,j)-metric(a,j)*metric(b,i)


def amplitude(a,b,i,j):
    return exchange(a,b,i,j,K1,K2)+exchange(a,b,j,i,K2,K1)-contact(a,b,i,j)


# Test the Ward identity by replacing either outgoing polarization with its
# momentum. Then sum physical polarizations and decompose the initial spin.
def main():
    spin = range(1,4)
    transverse = range(1,3)
    for a,b,j in product(spin,spin,transverse):
        assert sum(K1[i]*amplitude(a,b,i,j) for i in I)==0
        assert sum(K2[i]*amplitude(a,b,j,i) for i in I)==0
    assert any(sum(K1[i]*contact(a,b,i,j) for i in I)
               for a,b,j in product(spin,spin,transverse))
    print("DS-G31 both dark-photon Ward contractions cancel among exchange and contact graphs: PASS")
    squared = sum(amplitude(a,b,i,j)**2 for a,b,i,j in product(spin,spin,transverse,transverse))
    assert squared==152,squared
    print("DS-G32 threshold polarization sum is 152; sigma v = (38 pi/9) alpha_d^2/m_Z^2: PASS")

    trace_part = antisymmetric_part = Fraction(0)
    for i, j in product(transverse, repeat=2):
        trace_part += sum(amplitude(a, a, i, j) for a in spin)**2 / 3
        antisymmetric_part += sum(((amplitude(a, b, i, j) - amplitude(b, a, i, j)) / 2)**2
                                  for a, b in product(spin, repeat=2))
    assert (trace_part, antisymmetric_part, squared-trace_part-antisymmetric_part)==(24,0,128)
    print("DS-G33 spin-resolved polarization sums are S=0: 24, S=1: 0, S=2: 128: PASS")


if __name__=="__main__":
    main()
