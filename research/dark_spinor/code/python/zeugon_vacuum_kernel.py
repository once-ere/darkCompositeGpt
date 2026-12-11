# Check the static momentum-space kernel and a two-component radial trial
# state.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/zeugon_vacuum_kernel.py
# Compare stdout with results/zeugon_vacuum_kernel_python.txt.
"""Independent quadrature of the two-channel trial and angle kernels."""
from math import exp, hypot, isclose, sqrt


def simpson(f, lo, hi, panels=16384):
    step = (hi - lo) / panels
    odd = sum(f(lo + step * i) for i in range(1, panels, 2))
    even = sum(f(lo + step * i) for i in range(2, panels, 2))
    return step * (f(lo) + f(hi) + 4 * odd + 2 * even) / 3


p, k, alpha, mu = 0.3, 0.5, 0.1, 2.5
# Numerically average the massive and massless exchange denominators over
# polar angle to check their analytic logarithms.
angular = [simpson(lambda y: 0.5 / (p * p + k * k - 2 * p * k * y + mass * mass),
                   -1.0, 1.0) for mass in (1.0, 0.0)]
assert isclose(angular[0], 0.759125881138, rel_tol=0, abs_tol=1e-11)
assert isclose(angular[1], 4.620981203733, rel_tol=0, abs_tol=1e-11)
print(f"DS-B36 numerical_angle massive={angular[0]:.12f} massless={angular[1]:.12f}")


# Use normalized exponential radial functions and their derivatives in the
# selected charged and neutral trial components.
def orbital(beta):
    normalization = 2.0 * beta ** 1.5
    return (lambda r: normalization * r * exp(-beta * r),
            lambda r: normalization * (1.0 - beta * r) * exp(-beta * r))


p, n = 0.28058540, 0.61926231
up, dup = orbital(p)
un, dun = orbital(n)
integrate = lambda f: simpson(f, 0.0, 60.0)
assert all(isclose(integrate(lambda r: u(r) ** 2), 1, rel_tol=0, abs_tol=2e-10)
           for u in (up, un))

charged = integrate(lambda r: dup(r) ** 2 / (2 * mu) -
                    alpha * up(r) ** 2 / r if r else dup(0.0) ** 2 / (2 * mu))
neutral = integrate(lambda r: dun(r) ** 2 / (2 * mu))
mixing = -sqrt(2.0) * alpha * integrate(lambda r: exp(-r) * up(r) * un(r) / r if r else 0.0)
# Diagonalize the two-dimensional Rayleigh quotient. The lower eigenvalue is
# the trial upper bound on the full ground energy.
lowest = (charged + neutral - hypot(charged - neutral, 2.0 * mixing)) / 2.0
assert isclose(lowest, -0.013737720082, rel_tol=0, abs_tol=2e-11)
print(f"DS-B37 radial_quadrature trial_upper={lowest:.12f}")
