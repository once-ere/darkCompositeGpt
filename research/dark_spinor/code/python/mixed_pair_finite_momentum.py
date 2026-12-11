# Run from research/dark_spinor in Terminal:
#   python3 -B code/python/mixed_pair_finite_momentum.py
# Compare stdout with results/mixed_pair_finite_momentum_python.txt.
"""Numerical minimization of the logarithmic angular average in Revision 2."""
from math import exp, log, pi, sinh


def log_to(limit, panels=256):
    # x=limit*u^4 makes the logarithmic endpoint integrable with zero endpoint weight.
    def integrand(u):
        return 4 * limit * u**3 * (log(limit) + 4 * log(u)) if u else 0.0

    if limit == 0:
        return 0.0
    step = 1 / panels
    points = [integrand(i * step) for i in range(1, panels)]
    return step / 3 * (integrand(1) + 4 * sum(points[::2]) + 2 * sum(points[1::2]))


# Split the angle integral at the logarithmic threshold and integrate both
# sides in a regular endpoint coordinate.
def angular_log(z):
    return (log_to(1 + z) + log_to(z - 1)) / (2 * z)


# The dimensionless optimum balances the derivative of the angular response
# with the explicit momentum cost. Convert it to the shell mismatch and
# physical momentum.
if __name__ == "__main__":
    left, right = 1.05, 1.5
    for _ in range(53):
        a, b = (2 * left + right) / 3, (left + 2 * right) / 3
        if angular_log(a) < angular_log(b):
            right = b
        else:
            left = a
    optimum = (left + right) / 2
    inverse_coupling = 3 * pi / log(5)
    gap = 1 / sinh(inverse_coupling)
    onset = exp(-inverse_coupling - angular_log(optimum))
    momentum = 2 * optimum * onset * 0.02 / 0.2
    print(f"DS-B30 optimal_z={optimum:.10f} angular_log={angular_log(optimum):.10f}")
    print(f"DS-B31 mismatch_over_gap={onset/gap:.10f} mismatch_over_cutoff={onset:.10f} momentum_over_vector_mass={momentum:.10f}")
