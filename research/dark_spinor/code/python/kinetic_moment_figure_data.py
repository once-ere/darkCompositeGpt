# Transform retained abundance and asymmetry results into the units used in
# the plot.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/kinetic_moment_figure_data.py
# Compare stdout with figures/kinetic_moment_predictions.csv.
"""Rebuild the energy-moment plot input from the two verified calculation reports."""

from pathlib import Path
import re


# Require a named numerical output field in the input transcript rather than
# silently treating a missing field as zero.
def reported_value(report: str, field: str) -> float:
    match = re.search(rf"\b{field}=([0-9.eE+-]+)", report)
    if match is None:
        raise ValueError(f"Missing {field} in the result report")
    return float(match.group(1))


if __name__ == "__main__":
    results = Path(__file__).resolve().parents[2] / "results"
    kinetic = (results / "kinetic_energy_moment_rust.txt").read_text()
    fermion = (results / "dark_fermion_asymmetry_python.txt").read_text()
    # Subtract the common target abundance before scaling the residuals.
    # Express the asymmetry cap in separately labeled plot units.
    target = 0.120
    no_heating = (reported_value(kinetic, "no_heating_omega_h2") - target) * 1e6
    heating = (reported_value(kinetic, "omega_h2") - target) * 1e6
    asymmetry_limit = reported_value(fermion, "whole_budget_asymmetry_cap") * 1e15
    print("no_heating,heating,asymmetry_limit")
    print(f"{no_heating:.8f},{heating:.8f},{asymmetry_limit:.12f}")
