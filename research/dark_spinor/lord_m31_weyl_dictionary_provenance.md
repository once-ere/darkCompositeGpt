# Provenance of the Lord–M31 block conversion

<!-- CLAIMS: C-001 -->
Lord’s spin lift and Clifford blocks come from E. A. Lord, “General relativity from gauge invariance,” *Proc. Camb. Philos. Soc.* 69, 423–442 (1971), DOI 10.1017/S0305004100046862, printed pp. 433 and 436. The M31 ordering and spinor-coordinate action come from the supplied context_M31.md, Definitions 6.13 and 8.3 and Theorems 6.14, 7.4 and 8.4.

<!-- CLAIMS: C-002 -->
L-S01, L-S02 and L-S05 at 4c020fe verify the Lord form, the adjugate law and covariance. L-D07 at 4fa3c07 checks the sign in the minus-connection derivative. L-S08 and L-S09 at f578029 verify the block exchange, the contraction with lowered momentum or position components, the spin-singlet matrix congruence, and the two-column Weyl action. Python uses Gaussian-integer or dyadic entries and three finite determinant-one spin matrices. Wolfram uses a generic determinant-one chart and independently variable entries for the formal conjugate-transposed matrix, with exact arithmetic.

<!-- CLAIMS: C-003 -->
Run from the repository root on the project Mac. The recorded outputs are in research/dark_spinor/results under lord_m31_dictionary.

<!-- CLAIMS: C-004 -->
~~~sh
python3 -B research/dark_spinor/code/python/lord_m31_dictionary.py
gtimeout -k 5 55 /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run \
  "Get[\"$PWD/research/dark_spinor/code/wolfram/lord_m31_dictionary.wl\"];Exit[]"
~~~

<!-- CLAIMS: C-005 -->
This record identifies the Lorentz representations and their action on the classical loop coordinates. A quantum identification of the loop coordinates with the proposed dark Dirac operator and a dynamical selection of the full residual gauge group are **NOT COMPUTED**.
