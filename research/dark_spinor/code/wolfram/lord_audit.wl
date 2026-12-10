(* Exact Dirac-matrix audit of the conventions used in this project and two
   printed Section 4 formulas of E. A. Lord (1971). Run only with the local
   Wolfram application/kernel or WolframScript application. *)

ClearAll[check, root, resultDir, i2, z2, pauli, gamma, eta, cmat, theta,
  boost, spinorBoost, q, dGamma, lordCoeff, correctCoeff, lowerGamma,
  coeffs, testVector, extractedCoeffs, s, alpha, psi,
  gammaPrint, gammaCorrect, dpsi, residualPrint, residualCorrect];

root = ExpandFileName[FileNameJoin[{DirectoryName[$InputFileName], "../../../../"}]];
resultDir = FileNameJoin[{root, "research", "dark_spinor", "results"}];
If[!DirectoryQ[resultDir], CreateDirectory[resultDir, CreateIntermediateDirectories -> True]];

check[id_String, condition_, description_String] :=
  If[TrueQ[condition], Print[id <> " " <> description <> ": PASS"],
    Print[id <> " " <> description <> ": FAIL"]; Exit[1]];

i2 = IdentityMatrix[2];
z2 = ConstantArray[0, {2, 2}];
pauli = {
  {{0, 1}, {1, 0}},
  {{0, -I}, {I, 0}},
  {{1, 0}, {0, -1}}
};
gamma = Join[
  {ArrayFlatten[{{z2, i2}, {i2, z2}}]},
  (ArrayFlatten[{{z2, #}, {-#, z2}}] & /@ pauli)
];
eta = DiagonalMatrix[{1, -1, -1, -1}];
cmat = I gamma[[3]].gamma[[1]];

check["L-D01", And @@ Flatten[Table[
    FullSimplify[gamma[[mu + 1]].gamma[[nu + 1]] +
      gamma[[nu + 1]].gamma[[mu + 1]] == 2 eta[[mu + 1, nu + 1]] IdentityMatrix[4]],
    {mu, 0, 3}, {nu, 0, 3}]], "(+---) four-component Clifford algebra"];
check["L-D02", And @@ Flatten[Table[
    Tr[gamma[[mu + 1]].gamma[[nu + 1]]] == 4 eta[[mu + 1, nu + 1]],
    {mu, 0, 3}, {nu, 0, 3}]], "Dirac trace normalization tr(gamma_mu gamma_nu)=4 eta_mu_nu"];
lowerGamma = Table[eta[[n, n]] gamma[[n]], {n, 1, 4}];
coeffs = {2, -3, 4, 1};
testVector = Sum[coeffs[[n]] lowerGamma[[n]], {n, 1, 4}];
extractedCoeffs = Table[FullSimplify[(1/4) Tr[testVector.gamma[[n]]],
  Assumptions -> Element[theta, Reals]], {n, 1, 4}];
check["L-D09", extractedCoeffs == coeffs,
  "1/4 trace reconstructs all four Clifford-vector coefficients"];
check["L-D03", Transpose[cmat] == -cmat, "C=i gamma^2 gamma^0 is antisymmetric"];
check["L-D04", Transpose[gamma[[1]]].cmat.gamma[[1]] == -cmat,
  "C gamma^0 parity gives a pseudoscalar bilinear"];

(* Lord (4-20) prints 1/2 tr[(d_a gamma_b) gamma^e]. For 4x4 Dirac
   matrices the coefficient of a Clifford basis element is extracted with
   1/4 tr. q=3 is an exact, nonzero witness. *)
q = 3;
dGamma = q gamma[[1]];
lordCoeff = (1/2) Tr[dGamma.gamma[[1]]];
correctCoeff = (1/4) Tr[dGamma.gamma[[1]]];
check["L-D05", correctCoeff == q, "correct 1/4 Dirac-trace coefficient reproduces q"];
Print["L-F01 Lord (4-20) printed 1/2 trace coefficient: FAIL as printed; exact witness q=",
  q, ", printed result=", lordCoeff, ", required result=", correctCoeff];

(* Lord (4-13) defines D=d-Gamma. Equations (4-14)/(4-31), read literally,
   give Gamma'=S Gamma S^-1 + S d(S^-1). For psi'=S psi this leaves a factor
   2 dS psi. The corrected law is Gamma'=S Gamma S^-1 - S d(S^-1). *)
s = DiagonalMatrix[{Exp[I x], Exp[-I x]}];
psi = {1, 1};
dpsi = D[s.psi, x];
gammaPrint = s.D[Inverse[s], x];
gammaCorrect = -s.D[Inverse[s], x];
residualPrint = FullSimplify[dpsi - gammaPrint.s.psi];
residualCorrect = FullSimplify[dpsi - gammaCorrect.s.psi];
check["L-D06", FullSimplify[residualPrint == 2 D[s, x].psi],
  "printed (4-14)/(4-31) law leaves the predicted 2 dS psi residual"];
check["L-D07", FullSimplify[residualCorrect == ConstantArray[0, 2]],
  "corrected derivative sign makes D=d-Gamma covariant"];
Print["L-F02 Lord (4-14)/(4-31) transformation sign: FAIL as printed for D=d-Gamma; corrected law is Gamma'=S Gamma S^-1-S d(S^-1)."];

boost = DiagonalMatrix[{Exp[theta/2], Exp[-theta/2]}];
spinorBoost = ArrayFlatten[{{boost, z2}, {z2, Inverse[boost]}}];
check["L-D08", FullSimplify[Transpose[spinorBoost].cmat.spinorBoost == cmat],
  "Dirac pair bilinear is invariant under a z-boost in SL(2,C)"];

(* Lord (4-15) uses gamma_ab=[gamma_a,gamma_b]/2. A full repeated-index
   sum for antisymmetric a_abc includes both orders of its last two indices. *)
comm[a_, b_] := a.b - b.a;
upperBiv[c_, d_] := comm[gamma[[c]], gamma[[d]]]/2;
lowerBiv[c_, d_] := comm[lowerGamma[[c]], lowerGamma[[d]]]/2;
bivectorIdentity = Table[
  comm[upperBiv[c, d], lowerGamma[[b]]] ==
    2 (KroneckerDelta[d, b] gamma[[c]] - KroneckerDelta[c, b] gamma[[d]]),
  {b, 4}, {c, 4}, {d, 4}];
check["L-D10", And @@ Flatten[bivectorIdentity], "all Clifford bivector commutators"];

(* Check every independent antisymmetric coefficient basis vector and its
   raised-index and inverse-trace identities, with g=1 by linearity. *)
splitIdentity[i_, j_] := Module[{aux, conn, extraction},
  aux = Table[KroneckerDelta[c, i] KroneckerDelta[d, j] -
    KroneckerDelta[c, j] KroneckerDelta[d, i], {c, 4}, {d, 4}];
  conn = Total[Flatten[Table[aux[[c, d]] upperBiv[c, d]/2, {c, 4}, {d, 4}], 1]];
  extraction = Table[-Tr[lowerBiv[c, d].conn]/4, {c, 4}, {d, 4}];
  extraction == aux && And @@ Table[
    -comm[conn, lowerGamma[[b]]] == 2 aux[[b]].gamma, {b, 4}]
];
pairs = Subsets[Range[4], {2}];
check["L-D11", And @@ (splitIdentity @@@ pairs),
  "ordered antisymmetric sum gives 2 g a and its inverse is the -1/(4 g) trace"];

(* This witness preserves the Clifford relations: the derivative comes from
   differentiating a local conjugation by a spatial spin rotation. *)
rotationRate = upperBiv[2, 3]/2;
rotatedDerivative = comm[rotationRate, lowerGamma[[2]]];
rotatedCoefficient = Tr[rotatedDerivative.gamma[[3]]];
check["L-D12", rotatedDerivative == lowerGamma[[3]] &&
  rotatedCoefficient/4 == 1 && rotatedCoefficient/2 == 2,
  "admissible local spin rotation distinguishes quarter trace from half trace"];

Print["L-INFO Section 4 equation-by-equation status: only equations explicitly named in this report have program checks; all remaining equations 4-1 through 4-51 require the manual audit table in the Lord supplement and are not represented as fully computed."];
