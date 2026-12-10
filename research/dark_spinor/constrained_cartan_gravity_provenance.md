# Provenance of the constrained Cartan branch

<!-- CLAIMS: C-001 -->
The project Lorentz lift is in lord_spin_group.md. The kinetic obstruction for the two off-diagonal Lorentz representations is checked by DS-G17 and DS-G18 at 8c04ffc. The projection here follows the classical account of MacDowell and Mansouri and the Cartan treatment by Wise. [MacDowell and Mansouri, 1977](https://doi.org/10.1103/PhysRevLett.38.739), [Wise, sections 5.2–5.3](https://arxiv.org/pdf/gr-qc/0611154v2).

<!-- CLAIMS: C-002 -->
DS-G19, DS-G20 and DS-G21 are archived at 912e477. Both implementations calculate the Clifford brackets for both signs, the rank of the vacuum torsion equation, and the action contraction in a diagonal sectional-curvature family. Python uses exact rationals and Wolfram keeps six independent sectional curvatures.

<!-- CLAIMS: C-003 -->
Run from the repository root. The saved results begin with lord_cartan_branch in research/dark_spinor/results.

<!-- CLAIMS: C-004 -->
~~~sh
python3 -B research/dark_spinor/code/python/lord_cartan_branch.py
gtimeout -k 5 55 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run \
  "Get[\"$PWD/research/dark_spinor/code/wolfram/lord_cartan_branch.wl\"];Exit[]"
~~~
