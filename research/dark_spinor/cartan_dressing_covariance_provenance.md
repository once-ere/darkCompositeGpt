# Provenance of the Cartan compensator calculation

<!-- CLAIMS: C-001 -->
The earlier branch at 194a7c8 restricts the Cartan curvature and coframe, with the bracket checked by DS-G19 at 912e477. The algebraic replacement of a connection by a dressed variable is an established Lie-group construction. The calculation here applies it to the specific local $G/H$ model and its Dirac projection. [Fournel, François, Lazzarini, and Masson](https://arxiv.org/abs/1212.6702).

<!-- CLAIMS: C-002 -->
DS-G27 and DS-G28 at 3657e5a compare the full-group transformation before and after dressing and the covariant derivative after Lorentz projection. Python uses exact finite point jets with nonzero group slopes. Wolfram uses a polynomial local representation and compares the full expressions symbolically. Neither method solves for a physical compensator or counts modes of an unconstrained theory.

<!-- CLAIMS: C-003 -->
Run from the repository root on the project Mac. The saved outputs begin with cartan_dressing_covariance under research/dark_spinor/results.

<!-- CLAIMS: C-004 -->
~~~sh
python3 -B research/dark_spinor/code/python/cartan_dressing_covariance.py
gtimeout -k 5 55 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run \
  "Get[\"$PWD/research/dark_spinor/code/wolfram/cartan_dressing_covariance.wl\"];Exit[]"
~~~
