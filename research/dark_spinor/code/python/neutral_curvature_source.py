# Check the linear-curvature source with a proper-time regulator.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/neutral_curvature_source.py
# Compare stdout with results/neutral_curvature_source_python.txt.
"""Independent spectrum sum and analytic generalised integrals."""
from math import exp, log, pi

A = 3 / (4 * pi**2)
M2 = .01
gamma = .5772156649015328606


# Evaluate the exponential integral using the convergent series on the
# positive mass arguments in this benchmark.
def e1(z):
    term = total = -z
    for n in range(2, 50):
        term *= -z/n
        total += term/n
    return -gamma-log(z)-total


def e2(z):
    return exp(-z)-z*e1(z)


s = .2657164260567792
level = M2 + s*s
g = 1.25/(A*e2(M2))
assert abs(A*e2(level)-1/g)<1e-15
c = A/24*(e2(M2)-e2(level))
dr = -(A*s*e1(level)/12)/(2*A*s*s*e1(level))*2*s
epsilon = .001
# Use the spinor heat eigenvalues and their multiplicities on the round
# sphere. Subtract the leading term before estimating the linear curvature
# coefficient.
trace = sum((4/3)*(n+1)*(n+2)*(n+3)*exp(-epsilon*(n+2)**2) for n in range(1800))
slope = (1.5*epsilon**2*trace-1)/epsilon
assert abs(slope+1)<.001 and abs(dr+1/12)<1e-14
print(f"DS-G80 normalized_sphere_heat_slope={slope:.12f}")
print(f"DS-G81 curvature_coefficient={c:.12f} analytic_response_d_sigma2_d_r={dr:.12f}")
