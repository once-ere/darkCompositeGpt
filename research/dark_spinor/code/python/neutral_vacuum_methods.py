# Compare auxiliary-field and density functionals at the same cutoff.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/neutral_vacuum_methods.py
# Compare stdout with results/neutral_vacuum_methods_python.txt.
"""Direct radial integrals for the Revision 3 three-method comparison."""
import math
from neutral_vacuum import radial_integral

PREF = 3 / math.pi**2
M = 0.1


# Differentiate the Dirac sea energy with respect to the external
# pseudoscalar field to obtain the induced density.
def expectation(field):
    return PREF * field * radial_integral(lambda r: r**2 / math.sqrt(r**2 + M**2 + field**2))


def free_energy(field):
    return -PREF * radial_integral(
        lambda r: r**2 * (math.sqrt(r**2 + M**2 + field**2) - math.hypot(r, M))
    )


# Compare the equal energies at the saddle and the square difference off the
# saddle. Then compare direct and inverse susceptibility coefficients.
if __name__ == "__main__":
    critical = 1 / (PREF * radial_integral(lambda r: r**2 / math.hypot(r, M)))
    g = 1.25 * critical
    low, high = 0.1, 1.0
    for _ in range(47):
        field = (low + high) / 2
        if expectation(field) / field > 1 / g:
            low = field
        else:
            high = field
    field = (low + high) / 2
    p = expectation(field)
    energy = free_energy(field) + field**2 / (2 * g)
    sample = 0.3
    ps = expectation(sample)
    difference = sample**2 / (2 * g) - sample * ps + g * ps**2 / 2
    assert abs(energy - (free_energy(field) + field * p - g * p**2 / 2)) < 1e-14

    dressed = math.hypot(M, field)
    chi = PREF * radial_integral(lambda r: r**2 * (r**2 + M**2) / math.hypot(r, dressed)**3)
    hs_time = PREF / 4 * radial_integral(lambda r: r**2 * (r**2 + M**2) / math.hypot(r, dressed)**5)
    print(f"DS-G62 expectation={p:.12f} common_energy={energy:.12f} off_shell_difference={difference:.12f}")
    print(f"DS-G63 susceptibility={chi:.12f} hs_static={1/g-chi:.12f} ks_static={1/chi-g:.12f} "
          f"hs_time={hs_time:.12f} ks_time={hs_time/chi**2:.12f}")
