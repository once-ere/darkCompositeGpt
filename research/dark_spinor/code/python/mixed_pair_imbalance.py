# Compute the uniform mixed-pair gap and its stability at a species
# mismatch.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/mixed_pair_imbalance.py
# Compare stdout with results/mixed_pair_imbalance_python.txt.
"""Independently integrate the finite-shell Revision 2 grand potential."""
import math


# Use composite Simpson quadrature over the dimensionless radial shell.
def integrate(f, start, end, panels=4096):
    step = (end - start) / panels
    total = f(start) + f(end)
    for i in range(1, panels):
        total += (2 if i % 2 == 0 else 4) * f(start + i * step)
    return total * step / 3


# Locate the homogeneous energy crossing and the normal instability
# separately. The blocked gapless solution is evaluated with its curvature.
if __name__ == "__main__":
    inverse_coupling = 3 * math.pi / math.log(5)
    gap = 1 / math.sinh(inverse_coupling)
    vacuum_energy = gap**2 * inverse_coupling - 2 * integrate(
        lambda x: gap**2 / (math.hypot(x, gap) + x), 0, 1, 32768
    )
    crossing = math.sqrt(-vacuum_energy)
    normal_minimum = math.exp(-inverse_coupling)
    h = 0.6 * gap
    lo, hi = 0.0, h
    for _ in range(46):
        d = (lo + hi) / 2
        edge = math.sqrt(h**2 - d**2)
        integrated = integrate(lambda t: 1 / math.hypot(t, d), edge, 1, 65536)
        if integrated < inverse_coupling:
            lo = d
        else:
            hi = d
    gapless = (lo + hi) / 2
    edge = math.sqrt(h**2 - gapless**2)
    curvature = -2 * (h / edge - 1 / math.hypot(1, gapless))
    assert curvature < 0
    print(f"DS-B28 paired_gap={gap:.12f} crossing={crossing:.12f} ratio={crossing/gap:.12f}")
    print(f"DS-B29 normal_spinodal={normal_minimum:.12f} gapless_gap={gapless:.12f} curvature={curvature:.12f}")
