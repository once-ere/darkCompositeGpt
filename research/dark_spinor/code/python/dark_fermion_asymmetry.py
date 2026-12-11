# Convert a bound on massive matter density to a bound on the fermion number
# asymmetry.
# From research/dark_spinor, run with Python 3:
#   python3 -B code/python/dark_fermion_asymmetry.py
# Compare stdout with results/dark_fermion_asymmetry_python.txt.
"""A relic-density lower bound from a conserved fermion asymmetry."""
# Use the selected benchmark mass and the present entropy-to-critical-
# density conversion. The cap assigns the whole target density to the
# asymmetric component.
mass = 5 * 17204.444930
conversion = 2891.2 / 1.053672e-5
eta = .120 / (conversion * mass)
assert 5.08e-15 < eta < 5.09e-15
# Check that the total particle-plus-antiparticle count bounds the magnitude
# of their signed difference.
for particle, antiparticle in ((3., 1.), (1., 3.), (0., 2.)):
    assert particle + antiparticle >= abs(particle-antiparticle)
print(f"DS-G86 fermion_mass_gev={mass:.7f} whole_budget_asymmetry_cap={eta:.12e}")
