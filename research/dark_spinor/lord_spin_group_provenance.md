# Spin-group derivation provenance

<!-- CLAIMS: C-001 -->
The analysis used the supplied M31 context, Definition 7.1 and Theorems 7.2 and 7.4. The source for the local representation change was E. A. Lord, *General relativity from gauge invariance*, Proc. Camb. Philos. Soc. 69, 423–442 (1971), pp. 433 and 436. The audited equations are (4-1), (4-2), (4-3), (4-5), and the frame-fixed transformation in (4-30).

<!-- CLAIMS: C-002 -->
The Wolfram source and complete passing output are in commit 4c020fe. L-S01 tests the Hermitian-form equation and determinant of the spin lift. L-S02 tests the Lorentz interval and Clifford conjugation on a generic determinant-one chart. L-S05 checks the polynomial adjugate identity and Clifford square without chart denominators. Together the two checks support the derivation for all determinant-one matrices. L-S03 computes the rank of the infinitesimal image, and L-S06 computes the rank of the Pauli commutant constraints. L-S04 and L-S07 verify the block constraints that give the residual subgroup.

<!-- CLAIMS: C-003 -->
Run the following from the repository root on the project Mac.

<!-- CLAIMS: C-004 -->
```sh
cd research/dark_spinor/code/wolfram
gtimeout -k 5 75 \
  /Applications/Wolfram.app/Contents/MacOS/WolframKernel \
  -noprompt -run "Get[\"$PWD/spin_group_checks.wl\"];Exit[]"
```

<!-- CLAIMS: C-005 -->
The computation uses exact matrix entries and symbolic rational identities. The full derivation also uses polar decomposition and the inverse function theorem to pass from the local image to the connected Lorentz group. The subgroup result uses fixed tensors. A potential that makes them a vacuum, its fluctuation spectrum, and a unitary noncompact dynamics were not evaluated.
