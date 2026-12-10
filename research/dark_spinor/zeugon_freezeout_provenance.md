# Provenance of the zeugon freeze-out benchmark

<!-- CLAIMS: C-001 -->
The input charged-vector threshold rate DS-G32 is published at commit 0846427, with its exact symbolic and polarization checks at 94ad745. The cosmological comparison uses the Planck 2018 base model central cold-dark-matter density and the 2021 Particle Data Group table values $s_0=2891.2\,{\rm cm}^{-3}$ and $\rho_{\rm crit}/h^2=1.053672\times10^{-5}\,{\rm GeV\,cm}^{-3}$. The adopted unreduced Planck mass is $1.2209\times10^{19}\,{\rm GeV}$. [Planck 2018 cosmological parameters](https://arxiv.org/abs/1807.06209) and [PDG astrophysical constants](https://pdg.lbl.gov/2021/reviews/rpp2021-rev-astrophysical-constants.pdf).

<!-- CLAIMS: C-002 -->
The local Wolfram kernel verifies the symmetric charge counting, computes the tail integral symbolically, independently finds the positive matching mass, and evaluates the two-polarization radiation density (DS-G34, DS-G35, DS-G36, DS-G37). Python uses the positive quadratic root for the same matching prescription and tests it against the density target (DS-G36, DS-G37). The checked source and outputs are on main at commit ed52570. The archived outputs begin with zeugon_freezeout in research/dark_spinor/results. No numerical ODE is integrated.

<!-- CLAIMS: C-003 -->
From the repository root on the project Mac the commands are

<!-- CLAIMS: C-004 -->
    python3 -B research/dark_spinor/code/python/zeugon_freezeout.py
    gtimeout -k 5 55 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
      -noprompt -run "Get[\"$PWD/research/dark_spinor/code/wolfram/zeugon_freezeout.wl\"];Exit[]"
