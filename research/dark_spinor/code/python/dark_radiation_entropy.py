# Run from research/dark_spinor in Terminal:
#   python3 -B code/python/dark_radiation_entropy.py
# Compare stdout with results/dark_radiation_entropy_python.txt.
"""Evaluate separate visible and dark entropy benchmarks."""
from fractions import Fraction

VISIBLE_EARLY = Fraction(427, 4)
VISIBLE_LATE = 2 + Fraction(7, 8) * 6 * Fraction(4, 11)
VECTOR_LATE = 2


# Conserve entropy separately in the visible and dark sectors while their
# effective degrees of freedom change. Convert the resulting late
# temperature ratio to the equivalent neutrino energy density.
def thermal_history(initial_ratio, dark_entropy_early):
    dilution_cubed = VISIBLE_LATE * dark_entropy_early / (VISIBLE_EARLY * VECTOR_LATE)
    late_ratio = initial_ratio * float(dilution_cubed)**(1 / 3)
    extra_neutrinos = (8 / 7) * (11 / 4)**(4 / 3) * late_ratio**4
    return late_ratio, extra_neutrinos


if __name__ == "__main__":
    assert VISIBLE_LATE == Fraction(43, 11)
    # Three massless gauge vectors and a real adjoint scalar before breaking.
    boson_count = 3 * 2 + 3
    per_dirac_adjoint = Fraction(7, 8) * (4 * 3)
    print(f"DS-G54 g_visible_late={VISIBLE_LATE}; g_dark_late={VECTOR_LATE}")
    cases = (
        ("freeze-out ratio 0.5", 0.5, VECTOR_LATE),
        ("high-temperature ratio 1, one adjoint", 1.0, boson_count + per_dirac_adjoint),
        ("high-temperature ratio 1, two adjoints", 1.0, boson_count + 2 * per_dirac_adjoint),
    )
    for name, ratio, dark_entropy_early in cases:
        final_ratio, extra_neutrinos = thermal_history(ratio, dark_entropy_early)
        print(f"DS-G55 {name}: T_A/T_gamma={final_ratio:.12f} Delta_N_eff={extra_neutrinos:.12f}")
