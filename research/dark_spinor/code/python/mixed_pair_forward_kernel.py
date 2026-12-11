# Check the small-transfer transverse screening and logarithm in the shell
# exchange.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/mixed_pair_forward_kernel.py
# Compare stdout with results/mixed_pair_forward_kernel_python.txt.
"""Check the off-shell limit with a convergent binomial series."""
from math import hypot, log, log1p, pi, sinh

a = 0.1
term = 1.0
total = 0.0
# Accumulate the alternating series for the radial factor of the angular
# average.
for n in range(20):
    total += 2 * term / (2 * n + 1) ** 2
    term *= -a * a * (2 * n + 1) / (2 * n + 2)
assert abs(total - 1.998891875627) < 1e-8

# The benchmark gap fixes the units of the soft momentum and the static
# polarization. Compare the angular logarithm over successive decades.
delta = 0.02 / sinh(3 * pi / log(5))
s = 0.02 / hypot(0.02, delta)
c = (s - s ** 3 / 3) / 12
epsilon = 1 + 2 * (0.4 * pi) * (5 / (2 * pi ** 2)) * c * (0.2 / delta) ** 2
difference = log1p(1e12) - log1p(1e10)
assert abs(difference - 2 * log(10)) < 2e-10
print(f"DS-B42 epsilon={epsilon:.9f} q_star_over_mz={0.5 * delta:.12f} log_increment_per_decade={difference:.12f}")
print(f"DS-B43 radial_dimensionless_limit={total:.12f} radial_row={a * total / (2 * epsilon):.15f}")
