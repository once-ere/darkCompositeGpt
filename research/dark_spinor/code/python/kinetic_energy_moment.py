# Compute the velocity-selective annihilation energy moment in the Maxwell
# approximation.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/kinetic_energy_moment.py
# Compare stdout with results/kinetic_energy_moment_python.txt.
"""Verify the Coulomb energy moment and the relic-density conversion."""
from math import exp, expm1, pi, sqrt

x, alpha = 30000, 0.1
c = pi * alpha * sqrt(x)


# Use the Coulomb correction expressed in the dimensionless relative-speed
# variable w, with a limiting form at large exponent.
def correction(w, exponent):
    if not w or c/w > 80:
        return 0.0
    return 4 / sqrt(pi) * w**exponent * exp(-w*w) * (c/w) / expm1(c/w)


# Change the speed moment by inserting the indicated power of w before
# quadrature. Their ratio sets the loss of kinetic energy per annihilation.
def integral(exponent):
    n = 4096
    h = 10 / n
    terms = sum((2 if i % 2 == 0 else 4) * correction(i*h, exponent) for i in range(1,n))
    return 2*c/sqrt(pi) + h * (terms + correction(10, exponent)) / 3


zero, second = integral(2), integral(4)
assert abs(second/zero-1)<1e-7
assert 0 < 1.5-second/zero < 1
mass, population = 17204.444930, 2.541954630819e-14
omega = 2891.2 / 1.053672e-5 * mass * population
assert abs(omega-.12)<5e-7
print(f"DS-G85 second_to_first={second/zero:.12f} deposited_temperature_factor={1.5-second/zero:.12f} omega_h2_from_yield={omega:.11f}")
