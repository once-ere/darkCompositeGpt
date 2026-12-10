#!/usr/bin/env python3
"""Exact benchmark checks of the static vacuum two-body inequalities."""
from fractions import Fraction as F
from math import factorial, sqrt

alpha = F(1, 10)
mu = F(5, 2)  # mediator mass units
strength2 = 8 * mu**2 * alpha**2
assert strength2 == F(1, 2)
assert strength2 < 1
print(f"DS-B26 massive-only vacuum bound {sqrt(strength2):.12f} < 1: PASS")

def trial_energy(l):
    k = l + 1
    beta = mu * alpha / k

    def moment(power):
        return F(factorial(power)) / (2 * beta)**(power + 1)

    norm = moment(2 * k)
    kinetic = ((k*k + l*(l+1)) * moment(2*k-2) - 2*k*beta*moment(2*k-1)
               + beta**2 * norm) / (2*mu*norm)
    potential = -alpha * moment(2*k-1) / norm
    return kinetic + potential

s, p = trial_energy(0), trial_energy(1)
assert (s, p) == (F(-1, 80), F(-1, 320))
print(f"DS-B27 full static Coulomb trial E/m_Z <= {float(s):.12f} (S), {float(p):.12f} (P): PASS")
