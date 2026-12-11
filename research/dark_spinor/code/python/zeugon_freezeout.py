# Compute the prescribed matching estimate for a symmetric vector relic.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/zeugon_freezeout.py
# Compare stdout with results/zeugon_freezeout_python.txt.
"""Evaluate the prescribed one-channel zeugon freeze-out approximation."""
import math

ALPHA_D = 0.1
X_F = 25.0
TEMPERATURE_RATIO = 0.5
G_ENERGY = 106.75
G_ENTROPY = 106.75
PLANCK_MASS_GEV = 1.2209e19
CONVERSION_PER_GEV = 2891.2 / 1.053672e-5
TARGET_OMEGA_H2 = 0.120


# Use the nonrelativistic equilibrium yield at the chosen matching point.
# Integrate the inverse yield beyond it with the tree-level rate.
def matching_estimate():
    y_eq = (
        6 * (X_F / (2 * math.pi))**1.5 * math.exp(-X_F)
        * TEMPERATURE_RATIO**3 / (2 * math.pi**2 * G_ENTROPY / 45)
    )
    y_f = 2 * y_eq
    ell_gev = (
        math.sqrt(math.pi / 45) * G_ENTROPY / math.sqrt(G_ENERGY)
        * PLANCK_MASS_GEV / TEMPERATURE_RATIO * 19 * math.pi * ALPHA_D**2 / 9
    )
    tail_term = ell_gev / X_F
    linear_term = TARGET_OMEGA_H2 / y_f
    mass_gev = (
        linear_term + math.sqrt(linear_term**2 + 4 * CONVERSION_PER_GEV
                                * TARGET_OMEGA_H2 * tail_term)
    ) / (2 * CONVERSION_PER_GEV)
    y_infinity = 1 / (1 / y_f + tail_term / mass_gev)
    omega_h2 = CONVERSION_PER_GEV * mass_gev * y_infinity
    assert math.isclose(omega_h2, TARGET_OMEGA_H2, rel_tol=1e-14)
    return mass_gev, y_infinity, y_eq * tail_term / mass_gev


# The main report gives the mass in TeV and an independent dark-radiation
# conversion from the late temperature ratio.
if __name__ == "__main__":
    mass, yield_final, rate_over_hubble = matching_estimate()
    delta_neff = (8 / 7) * (11 / 4)**(4 / 3) * TEMPERATURE_RATIO**4
    print(f"DS-G36 m_Z/TeV={mass / 1000:.12f} Y_infinity={yield_final:.12e}")
    print(f"DS-G36 Gamma_eq/H={rate_over_hubble:.12f} Omega_h2={TARGET_OMEGA_H2:.12f}")
    print(f"DS-G37 Delta_N_eff(T_dark/T_gamma=0.5)={delta_neff:.12f}")
