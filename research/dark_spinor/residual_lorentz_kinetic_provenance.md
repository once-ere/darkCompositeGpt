# Provenance of the residual Lorentz kinetic classification

<!-- CLAIMS: C-001 -->
The input is the proposed algebraic stabilizer in lord_spin_group.md at bb972c1. Its Hermitian form pairs the upper and lower Weyl blocks. The determinant-one block lift is checked by L-S01 at 4c020fe. The earlier full-algebra kinetic obstruction and one-generator energy convention are recorded by DS-G15 and DS-G16 at ab5bf83 and the independently reviewed noncompact_gauge_kinetic.md at a687950.

<!-- CLAIMS: C-002 -->
DS-G17 and DS-G18 at 8c04ffc construct the complement and classify its real symmetric forms. Python checks the action with all six real Lie-algebra generators and ranks the invariance equations using rational elimination. Wolfram independently checks finite conjugation on a generic determinant-one chart and computes the rank of the linear system for the nine-dimensional real tangent representation. The nullspace dimension is four. Both implementations verify that the displayed form spans this space, including the off-diagonal coupling between the two copies.

<!-- CLAIMS: C-003 -->
Run from the repository root on the project Mac. The saved outputs begin with residual_lorentz_kinetic in research/dark_spinor/results.

<!-- CLAIMS: C-004 -->
~~~sh
python3 -B research/dark_spinor/code/python/residual_lorentz_kinetic.py
gtimeout -k 5 55 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run \
  "Get[\"$PWD/research/dark_spinor/code/wolfram/residual_lorentz_kinetic.wl\"];Exit[]"
~~~
