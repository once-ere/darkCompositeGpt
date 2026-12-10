# Provenance of the single-field particle–antiparticle test

<!-- CLAIMS: C-001 -->
The Dirac block conventions and spin phases are recorded in the supplied context_M31.md, Definition 8.3 and Section 9. The constant block conversion is checked in the Lord–M31 dictionary by L-S08 at f578029. Dark gauge singlet properties use the same real adjoint contraction as DS-G04. The earlier positive-energy two-particle check DS-G13 and the opposite-parity construction DS-G14 have their own model notes and retain their original scope.

<!-- CLAIMS: C-002 -->
DS-G25 and DS-G26 at f80fd05 verify the rest-spin antisymmetric tensor, the parity conjugation, and the incompatible zero-temperature population inequalities. Python checks the exact spin basis and integer occupation witnesses. Wolfram uses independent spinor components and solves the inequalities over the reals. The population test is for a free reference dispersion with one common conserved charge.

<!-- CLAIMS: C-003 -->
Run from the repository root on the project Mac. Output filenames begin with single_dark_particle_antiparticle under research/dark_spinor/results.

<!-- CLAIMS: C-004 -->
~~~sh
python3 -B research/dark_spinor/code/python/single_dark_particle_antiparticle.py
gtimeout -k 5 55 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run \
  "Get[\"$PWD/research/dark_spinor/code/wolfram/single_dark_particle_antiparticle.wl\"];Exit[]"
~~~
