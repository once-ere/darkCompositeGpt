# Provenance of the fixed-number pair example

<!-- CLAIMS: C-001 -->
The spin-singlet and contextual internal-triplet example is documented in m31_worked_examples.md at adbaf2b. Its explicit matrix test is DS-G24 at 3cbe069. The many-body example here adds an assumed fully paired orbital space and number-conserving transfer Hamiltonian. Its large-eigenvalue diagnostic follows the pair-density criterion for off-diagonal long-range order. [Yang, 1962](https://doi.org/10.1103/RevModPhys.34.694).

<!-- CLAIMS: C-002 -->
DS-B24 and DS-B25 in 20225fc enumerate pair transfers exactly in Python and Wolfram. Both compare counting formulas over small fully paired systems. Python checks multiplicities by rational ranks in the four-orbital example, and Wolfram calculates the exact eigenvalues in that example. The model supplies an illustrative excitation gap in the prescribed subspace.

<!-- CLAIMS: C-003 -->
Run from the repository root. The saved outputs begin with finite_pair_condensate under research/dark_spinor/results.

<!-- CLAIMS: C-004 -->
~~~sh
python3 -B research/dark_spinor/code/python/finite_pair_condensate.py
gtimeout -k 5 55 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run \
  "Get[\"$PWD/research/dark_spinor/code/wolfram/finite_pair_condensate.wl\"];Exit[]"
~~~
