#!/usr/bin/env python3
# Verify the contracted covector commutator for the Weyl part of one
# curvature.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/lord_weyl_current.py
# Compare stdout with results/lord_weyl_current_python.txt.
"""Check the double divergence of the four-dimensional Weyl tensor."""
from fractions import Fraction
from itertools import product

from lord_sourced_curvature import I, ETA, SLOTS, kulkarni, metric, ricci_lord


# Use the second derivatives of a local metric with vanishing first
# derivatives to construct the curvature at its origin.
def curvature_from_metric_jet(seed):
    def second(a, b, c, d):
        return (a + b + 1)**2 * (c + d + seed)**3 + (a*b + seed) * (c*d + 1)**2

    return {(a, b, c, d): Fraction(second(a, d, b, c) + second(b, c, a, d)
                                  - second(b, d, a, c) - second(a, c, b, d), 2)
            for a, b, c, d in SLOTS}


# Subtract the Ricci and scalar terms from curvature using the four-
# dimensional trace decomposition.
def remove_traces(curv):
    ricci = [[ricci_lord(curv, a, b) for b in I] for a in I]
    scalar = sum(ETA[a] * ricci[a][a] for a in I)
    return {(a, b, c, d): curv[a, b, c, d] + kulkarni(a, b, c, d, ricci) / 2
            - scalar * (metric(a, c) * metric(b, d) - metric(a, d) * metric(b, c)) / 6
            for a, b, c, d in SLOTS}


# Apply curvature to each of the four covariant indices of the Weyl
# tensor and contract the derivative indices using the Lorentz metric.
def contracted_commutator(curv, weyl, c, d):
    return sum(ETA[a] * ETA[b] * ETA[k] * (
        curv[a, b, a, k] * weyl[k, b, c, d]
        + curv[a, b, b, k] * weyl[a, k, c, d]
        + curv[a, b, c, k] * weyl[a, b, k, d]
        + curv[a, b, d, k] * weyl[a, b, c, k])
        for a, b, k in product(I, repeat=3))


def main():
    for seed in (1, 3):
        curv = curvature_from_metric_jet(seed)
        weyl = remove_traces(curv)
        assert any(weyl.values())
        assert weyl != curv
        assert all(ricci_lord(weyl, a, b) == 0 for a, b in product(I, repeat=2))
        assert all(contracted_commutator(curv, weyl, c, d) == 0
                   for c, d in product(I, repeat=2))
    assert any(contracted_commutator(curvature_from_metric_jet(1),
                                    remove_traces(curvature_from_metric_jet(3)), c, d)
               for c, d in product(I, repeat=2))
    print("L-D56 contracted covector commutator vanishes for the Weyl part of the same curvature: PASS")


if __name__ == "__main__":
    main()
