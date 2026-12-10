(* Exact group identities for the Dirac lift and the proposed SU(2,2)
   order-parameter stabilizer. Use the kernel in the local Wolfram app. *)
ClearAll[check];
check[id_, result_, note_] := If[TrueQ[result],
   Print[id <> " " <> note <> ": PASS"],
   Print[id <> " " <> note <> ": FAIL"]; Exit[1]];

one = IdentityMatrix[2];
zero = ConstantArray[0, {2, 2}];
pauli = {{{0, 1}, {1, 0}}, {{0, -I}, {I, 0}}, {{1, 0}, {0, -1}}};
barPauli = Prepend[-pauli, one];
sigma = Prepend[pauli, one];
eps2 = {{0, 1}, {-1, 0}};
hermitianForm = ArrayFlatten[{{zero, one}, {one, zero}}];
grading = ArrayFlatten[{{one, zero}, {zero, -one}}];
areaForm = ArrayFlatten[{{eps2, zero}, {zero, zero}}];

(* A generic invertible complex 2x2 block A. The metric equation
   determines the second diagonal block B=(A^dagger)^-1. *)
matA = {{aa, ab}, {ac, ad}};
matAdj = {{baa, bac}, {bab, bad}};
matB = Inverse[matAdj];
lift = ArrayFlatten[{{matA, zero}, {zero, matB}}];
liftAdj = ArrayFlatten[{{matAdj, zero}, {zero, Inverse[matA]}}];
zero4 = ConstantArray[0, {4, 4}];
same[a_, b_] := TrueQ[Map[Together, a - b, {ArrayDepth[a]}] === ConstantArray[0, Dimensions[a]]];
check["L-S01", same[liftAdj.hermitianForm.lift, hermitianForm] &&
   Together[Det[lift] - Det[matA]/Det[matAdj]] === 0,
   "Dirac lift preserves off-diagonal Hermitian form and gives determinant ratio"];

gammaBlocks[sig_, sigBar_] := ArrayFlatten[{{zero, sig}, {sigBar, zero}}];
minusEpsTranspose[mat_] := -eps2.Transpose[mat].eps2;
x = x0 one + x1 pauli[[1]] + x2 pauli[[2]] + x3 pauli[[3]];
y = matA.x.matAdj;
sl2Rules = {ad -> (1 + ab ac)/aa, bad -> (1 + bab bac)/baa};
liftSL2 = lift /. sl2Rules;
ySL2 = y /. sl2Rules;
check["L-S02", same[liftSL2.gammaBlocks[x, minusEpsTranspose[x]].Inverse[liftSL2],
     gammaBlocks[ySL2, minusEpsTranspose[ySL2]]] &&
   Together[Det[ySL2] - (x0^2 - x1^2 - x2^2 - x3^2)] === 0,
   "Dirac conjugation agrees with Hermitian-vector action and preserves interval"];

(* The Pauli action has a full-rank differential. Generator parameters are
   real: three Hermitian boosts and three anti-Hermitian rotations. *)
variation[gen_, vec_] := gen.vec + vec.ConjugateTranspose[gen];
gens = Join[pauli/2, -I pauli/2];
jacobianCols = Table[Flatten[Table[Tr[sigma[[n]].variation[gen, sig]]/2,
     {sig, sigma}, {n, 4}]], {gen, gens}];
check["L-S03", MatrixRank[jacobianCols] == 6,
   "three boost and three rotation variations span a six-dimensional image"];

(* For g preserving J, fixing Q forces the off-diagonal blocks of g to
   vanish. Fixing the contravariant antisymmetric tensor then imposes det A=1. *)
offB = {{b11, b12}, {b21, b22}};
offC = {{c11, c12}, {c21, c22}};
unrestricted = ArrayFlatten[{{matA, offB}, {offC, {{d11, d12}, {d21, d22}}}}];
check["L-S04", same[unrestricted.grading - grading.unrestricted,
   ArrayFlatten[{{zero, -2 offB}, {2 offC, zero}}]] &&
   same[lift.areaForm.Transpose[lift], Det[matA] areaForm] &&
   same[ConjugateTranspose[grading].hermitianForm + hermitianForm.grading, zero4] &&
   Tr[grading] == 0,
   "grading and skew-form joint stabilizer imposes Dirac SL(2,C) blocks"];

(* The Clifford embedding follows from the adjugate identity for every
   2x2 matrix. This polynomial check also covers points outside the chart
   used for the direct conjugation check above. *)
adjugate2[m_] := minusEpsTranspose[m];
check["L-S05", same[adjugate2[y], adjugate2[matAdj].adjugate2[x].adjugate2[matA]] &&
   same[gammaBlocks[x, adjugate2[x]].gammaBlocks[x, adjugate2[x]],
     Det[x] IdentityMatrix[4]],
   "two-by-two adjugate reverses products and gives the Clifford square"];

(* A matrix commuting with all Pauli matrices is scalar: the coefficients
   of its two off-diagonals and its diagonal difference have full rank 3. *)
probe = {{u, v}, {w, 0}};
kernelMap = Flatten[(probe.# - #.probe) & /@ pauli];
kernelJac = Table[Coefficient[value, parameter], {value, kernelMap}, {parameter, {u,v,w}}];
check["L-S06", MatrixRank[kernelJac] == 3,
   "Pauli commutant consists only of scalar matrices"];

(* The Weyl skew form is preserved by determinant-one matrices. The
   adjoint-inverse block then preserves the same form on its Weyl space. *)
check["L-S07", same[Transpose[matA].eps2.matA, Det[matA] eps2] &&
   same[Transpose[matB].eps2.matB, Det[matB] eps2],
   "both Weyl skew forms scale by the determinant of their block"];
