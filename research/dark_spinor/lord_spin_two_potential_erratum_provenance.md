# Provenance of the weak spin-two potential correction

<!-- CLAIMS: C-001 -->
The primary source is E. A. Lord, “General relativity from gauge invariance,” *Proc. Camb. Philos. Soc.* 69, 423–442 (1971), DOI 10.1017/S0305004100046862. The supplied scan was used on printed pp. 439–440. Its SHA-256 is recorded below. Equations (5-11) through (5-16) were checked in the project’s affine and bivector conventions.

<!-- CLAIMS: C-002 -->
~~~text
c928b11e5721bb37093f9b19b19e8e9d4a743fcd3f8f4779e804845fcaff2275
~~~

<!-- CLAIMS: C-003 -->
L-D33 and L-D34 at 4254118 establish the metric slope and mixed connection for the fixed frame profile using the full ordered bivector convention. L-D57 at 058e7d4 constructs a compatible torsion-free connection from exact metric jets and alternates two covector derivatives. The Python and Wolfram witnesses use different metric components and have a nonzero quadratic curvature term. L-D58 at 058e7d4 uses a nonsymmetric profile with exact first derivatives in Python and 64 independent first-derivative components in Wolfram. Both programs reproduce the corrected normalization and distinguish it from the printed (5-16).

<!-- CLAIMS: C-004 -->
Run these commands from the repository root on the project Mac. The two outputs are saved under research/dark_spinor/results with filenames beginning lord_spin_two_potentials.

<!-- CLAIMS: C-005 -->
~~~sh
python3 -B research/dark_spinor/code/python/lord_spin_two_potentials.py
gtimeout -k 5 55 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run \
  "Get[\"$PWD/research/dark_spinor/code/wolfram/lord_spin_two_potentials.wl\"];Exit[]"
~~~

<!-- CLAIMS: C-006 -->
The tests cover the local torsion-free geometric identity and the first-order profile relation. The derivation of a microscopic dark stress tensor and the evolution of a nonlinear metric sourced by the dark spinor are **NOT COMPUTED** here.
