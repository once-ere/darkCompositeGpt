"""A relic-density lower bound from a conserved fermion asymmetry."""
mass = 5 * 17204.444930
conversion = 2891.2 / 1.053672e-5
eta = .120 / (conversion * mass)
assert 5.08e-15 < eta < 5.09e-15
for particle, antiparticle in ((3., 1.), (1., 3.), (0., 2.)):
    assert particle + antiparticle >= abs(particle-antiparticle)
print(f"DS-G86 fermion_mass_gev={mass:.7f} whole_budget_asymmetry_cap={eta:.12e}")
