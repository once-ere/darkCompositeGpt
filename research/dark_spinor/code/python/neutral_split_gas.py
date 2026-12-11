# Run from research/dark_spinor in Terminal:
#   python3 -B code/python/neutral_split_gas.py
# Compare stdout with results/neutral_split_gas_python.txt.
"""Independent chemical-potential solve at fixed neutral particle number."""
from math import sqrt

# Use the two selected mass splittings for one and two adjoints. Impose
# charge neutrality and fixed total number with equal opposite-charge
# radii.
for n,d in ((1,sqrt(23/24)),(2,sqrt(31/36))):
    M=5
    chem=5.1
    for _ in range(8):
        # Equal charged Fermi radii imply mu_Q=M*d/mu.
        s=chem*chem-M*M
        kc=sqrt(s*(1-d*d/(chem*chem)))
        k0=sqrt(s)
        jac=(6*kc*(chem-d*d*M*M/chem**3)+3*k0*chem)
        chem-=(2*kc**3+k0**3-3)/jac
    q=M*d/chem
    kc=sqrt((chem+q)**2-(M+d)**2)
    k0=sqrt(chem*chem-M*M)
    assert abs(2*kc**3+k0**3-3)<1e-10
    print(f"DS-B46 adjoints={n} mu={chem:.12f} gauge_multiplier={q:.12f} charged_kf={kc:.12f} neutral_kf={k0:.12f}")
    # The velocity difference affects the excitation minimum even when the
    # two charged Fermi momenta coincide.
    eta=-q/chem
    print(f"DS-B47 adjoints={n} velocity_asymmetry={eta:.12f} excitation_gap_over_input_gap={sqrt(1-eta*eta):.12f}")
