#!/usr/bin/env python3
# Run from research/dark_spinor in Terminal:
#   python3 -B code/python/rpa_shell.py
# Compare stdout with results/rpa_shell_python.txt.
"""Static normal-state density screening for two charged adjoint flavors."""
from math import atanh, isclose, log1p, pi, sinh, sqrt
from screened_shell import ALPHA, FERMI, MASS, ZEUGON, DENSITY, eigenchannel

CHARGES = (-1, 0, 1) * 2


# Use the static density response in units of its zero-transfer value.
# Supply the endpoint limits explicitly where the analytic quotient has a
# removable singularity.
def lindhard(x):
    if x == 0.0:
        return 1.0
    if x == 1.0:
        return 0.5
    return 0.5 + (1 - x * x) * atanh(x) / (2 * x)


# Sum the squared gauge weights over occupied species and include both spin
# states in the density of states.
def normal_screening_mass_squared():
    return 4 * pi * ALPHA * sum(q * q for q in CHARGES) * MASS * FERMI / pi**2


def angle_average(mass_squared, size):
    # Composite Simpson quadrature of the static angular integral.
    def y(x):
        return 8 * pi * ALPHA * x / (4 * FERMI**2 * x**2 + mass_squared * lindhard(x))

    return (y(0) + y(1) + sum(
        (4 if j % 2 else 2) * y(j / size) for j in range(1, size)
    )) / (3 * size)


def main():
    mu = FERMI**2 / (2 * MASS)

    def density(chemical_potential):
        return (2 * MASS * chemical_potential) ** 1.5 / (3 * pi**2)

    step = 1e-5 * mu
    difference = (density(mu + step) - density(mu - step)) / (2 * step)
    assert isclose(difference, MASS * FERMI / pi**2, rel_tol=1e-9)
    assert isclose(normal_screening_mass_squared(), 8 / pi)
    assert lindhard(0.0) == 1.0 and lindhard(1.0) == 0.5
    assert 0.5 < lindhard(0.75) < lindhard(0.25) < 1.0
    print("DS-B15 normal-state charge susceptibility and screening scale: PASS")

    mass_squared = normal_screening_mass_squared()
    contact = pi * ALPHA / FERMI**2 * log1p(4 * FERMI**2 / mass_squared)
    a = angle_average(mass_squared, 65536)
    assert isclose(a, angle_average(mass_squared, 32768), rel_tol=2e-10)
    assert a > contact > 0
    _, off, *_ = eigenchannel(sqrt(mass_squared))
    upper = (a + sqrt(a * a + 4 * off * off)) / 2
    gap = 1 / sinh(1 / (DENSITY * upper))
    print("DS-B16 momentum-dependent static angular match and projected gap: PASS")
    print(f"mD/mZ={sqrt(mass_squared)/ZEUGON:.12f}; a={a:.12f}; "
          f"a_contact={contact:.12f}; G+={upper:.12f}; gap/wc={gap:.12f}")


if __name__ == "__main__":
    main()
