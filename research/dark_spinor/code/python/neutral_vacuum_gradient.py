# Compute spatial derivatives of the interband pseudoscalar response.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/neutral_vacuum_gradient.py
# Compare stdout with results/neutral_vacuum_gradient_python.txt.
"""Direct small-momentum integration of the neutral contact response."""
from math import hypot, pi, sqrt
from neutral_vacuum import radial_integral

BARE = 0.1
PREF = 3 / pi**2


# Use the symmetric routing of the external momentum into plus and minus
# shifts and include the corresponding interband matrix element.
def susceptibility(q, t, mass, field_squared):
    def shell(p):
        def angular(cosine):
            center = p**2 + q**2 / 4 + mass**2
            e1, e2 = sqrt(center + p * q * cosine), sqrt(center - p * q * cosine)
            energy = e1 + e2
            trace = 1 + (p**2 - q**2 / 4 + BARE**2 - field_squared) / (e1 * e2)
            return trace * energy / (energy**2 - t)

        return p**2 * radial_integral(angular, panels=128)

    return PREF * radial_integral(shell, panels=512)


# Extract the coefficient quadratic in momentum at zero frequency and at the
# pole using centered differences in momentum squared.
if __name__ == "__main__":
    zero_gap = radial_integral(lambda p: p**2 / hypot(p, BARE))
    low, high = BARE, 2.0
    for _ in range(48):
        m = (low + high) / 2
        if radial_integral(lambda p: p**2 / hypot(p, m)) > zero_gap / 1.25:
            low = m
        else:
            high = m
    mass = (low + high) / 2
    field_squared = mass**2 - BARE**2
    pole = 4 * field_squared

    def gradient(t):
        static = susceptibility(0, t, mass, field_squared)
        def estimate(step):
            return (static - susceptibility(step, t, mass, field_squared)) / step**2
        return (4 * estimate(0.0015) - estimate(0.003)) / 3

    static = gradient(0)
    pole_gradient = gradient(pole)
    moment = PREF * radial_integral(lambda p: p**2 / (hypot(p, mass) * (4 * (p**2 + mass**2) - pole)))
    print(f"DS-G64 static_spatial={static:.10f}")
    print(f"DS-G65 pole_gradient={pole_gradient:.10f} dispersion_coefficient={pole_gradient/moment:.10f}")
