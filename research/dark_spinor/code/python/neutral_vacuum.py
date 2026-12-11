# Evaluate the neutral pseudoscalar saddle at a fixed sharp spatial cutoff.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/neutral_vacuum.py
# Compare stdout with results/neutral_vacuum_python.txt.
"""Independent quadrature for the Revision 3 parity-breaking vacuum benchmark."""
import math


# Apply composite Simpson quadrature up to unit cutoff. The caller puts
# the radial phase-space factor p squared into the integrand.
def radial_integral(func, panels=4096):
    step = 1 / panels
    total = func(0.0) + func(1.0)
    for i in range(1, panels):
        total += (2 if i % 2 == 0 else 4) * func(i * step)
    return total * step / 3


# The inverse zero-field susceptibility fixes the critical coupling.
# Above it, solve the nonzero-field condition and test the curvature and
# energy difference.
if __name__ == "__main__":
    m = 0.1
    prefactor = 3 / math.pi**2

    def slope(field):
        return prefactor * radial_integral(lambda p: p**2 / math.sqrt(p**2 + m**2 + field**2))

    critical = 1 / slope(0)
    coupling = 1.25 * critical
    lo, hi = 0.0, 2.0
    assert slope(lo) > 1 / coupling > slope(hi)
    for _ in range(46):
        point = (lo + hi) / 2
        if slope(point) > 1 / coupling:
            lo = point
        else:
            hi = point
    field = (lo + hi) / 2
    mass = math.hypot(m, field)
    minimum = field**2 / (2 * coupling) - prefactor * radial_integral(
        lambda p: p**2 * (math.hypot(p, mass) - math.hypot(p, m))
    )
    curvature = prefactor * field**2 * radial_integral(
        lambda p: p**2 / math.hypot(p, mass)**3
    )
    print(f"DS-G56 critical_g={critical:.12f}")
    print(f"DS-G57 field={field:.12f} mass={mass:.12f} vacuum_energy={minimum:.12f} curvature={curvature:.12f} threshold={2 * mass:.12f}")
