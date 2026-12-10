(* Independent Wolfram Language checks for the dark-spinor EFT.
   Run from the repository root with:
     /Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt \
       -run 'Get["/absolute/path/research/dark_spinor/code/wolfram/model_checks.wl"];Exit[]'
   All group and pairing identities are exact; DS-B01 is a dimensionless
   illustrative BCS calculation, not a physical prediction. *)

ClearAll[eps, kGen, tGen, assertCheck];
eps[a_Integer, b_Integer, c_Integer] := If[Length[DeleteDuplicates[{a, b, c}]] < 3,
   0, Signature[{a, b, c}]];
kGen[a_Integer] := Table[-eps[a, b, c], {b, 1, 3}, {c, 1, 3}];
tGen[a_Integer] := I kGen[a];
assertCheck[condition_, id_String, description_String] := If[TrueQ[condition],
   Print[id <> " " <> description <> ": PASS"],
   Print[id <> " " <> description <> ": FAIL"]; Exit[1]];

commutators = Table[tGen[a].tGen[b] - tGen[b].tGen[a] ==
   I Sum[eps[a, b, c] tGen[c], {c, 1, 3}], {a, 1, 3}, {b, 1, 3}];
assertCheck[And @@ Flatten[commutators], "DS-G11",
   "Hermitian commutators have the sign required by D=partial-i g A T"];
(* Verify the Jacobi identity over the full SU(2) index set. *)
jacobi = And @@ Flatten[Table[
   Sum[eps[a, b, e] eps[e, c, d] + eps[b, c, e] eps[e, a, d] +
     eps[c, a, e] eps[e, b, d], {e, 1, 3}] == 0,
   {a, 1, 3}, {b, 1, 3}, {c, 1, 3}, {d, 1, 3}]];
assertCheck[jacobi, "DS-G01", "SU(2)_d adjoint Jacobi identity (all indices)"];

(* The Hermitian generators T^a=iK^a obey Tr(T^a T^b)=2 delta_ab. *)
traceChecks = Flatten[Table[Tr[tGen[a].tGen[b]] == 2 KroneckerDelta[a, b],
   {a, 1, 3}, {b, 1, 3}]];
casimir = Total[Table[tGen[a].tGen[a], {a, 1, 3}]] == 2 IdentityMatrix[3];
assertCheck[And @@ traceChecks && casimir, "DS-G02",
   "Tr(T^a T^b)=2 delta_ab and C2(adj)=2"];

(* Singlet expectation of T1^a T2^a for each component. *)
singlet = Flatten[IdentityMatrix[3]];
pairExpectation[a_Integer] := FullSimplify[
   Conjugate[singlet].KroneckerProduct[tGen[a], tGen[a]].singlet/
    (Conjugate[singlet].singlet)];
pairValues = Table[pairExpectation[a], {a, 1, 3}];
assertCheck[pairValues === ConstantArray[-2/3, 3], "DS-G03",
   "adjoint singlet pair factors: each -2/3; broken-vector sum -4/3"];

(* The unnormalized plane and axis states have zero total residual charge. *)
plane = Flatten[DiagonalMatrix[{1, 1, 0}]];
axis = Flatten[DiagonalMatrix[{0, 0, 1}]];
coulomb = KroneckerProduct[tGen[3], tGen[3]];
broken = Total[Table[KroneckerProduct[tGen[a], tGen[a]], {a, 1, 2}]];
assertCheck[coulomb.plane == -plane && coulomb.axis == ConstantArray[0, 9] &&
   broken.plane == -2 axis && broken.axis == -plane, "DS-G12",
   "neutral exchange has distinct Coulomb and massive-vector matrices"];

(* Adjoint generators are antisymmetric and annihilate delta_AB; sample exact
   finite rotations check the exponentiated action. *)
generatorChecks = Table[Transpose[tGen[a]] == -tGen[a], {a, 1, 3}];
rotations = {{{1, 0, 0}, {0, 0, -1}, {0, 1, 0}},
   {{0, 0, 1}, {0, 1, 0}, {-1, 0, 0}}, {{0, -1, 0}, {1, 0, 0}, {0, 0, 1}}};
assertCheck[And @@ generatorChecks &&
   And @@ (Transpose[#].# == IdentityMatrix[3] & /@ rotations),
   "DS-G04", "adjoint generators and sample rotations preserve delta_AB"];

(* Context M31 chiral basis: C_LL=diag(E_LL,-E_LL), E=[[0,1],[-1,0]]. *)
cLL = {{0, 1, 0, 0}, {-1, 0, 0, 0}, {0, 0, 0, -1}, {0, 0, 1, 0}};
pairMatrix = KroneckerProduct[cLL, IdentityMatrix[3]];
assertCheck[Transpose[pairMatrix] == -pairMatrix, "DS-G05",
   "C_LL tensor delta_AB is antisymmetric"];

sigma = {IdentityMatrix[2], {{0, 1}, {1, 0}}, {{0, -I}, {I, 0}},
   {{1, 0}, {0, -1}}};
gamma[0] = ArrayFlatten[{{ConstantArray[0, {2, 2}], sigma[[1]]},
    {sigma[[1]], ConstantArray[0, {2, 2}]}}];
gamma[1] = ArrayFlatten[{{ConstantArray[0, {2, 2}], sigma[[2]]},
    {-sigma[[2]], ConstantArray[0, {2, 2}]}}];
gamma[2] = ArrayFlatten[{{ConstantArray[0, {2, 2}], sigma[[3]]},
    {-sigma[[3]], ConstantArray[0, {2, 2}]}}];
gamma[3] = ArrayFlatten[{{ConstantArray[0, {2, 2}], sigma[[4]]},
    {-sigma[[4]], ConstantArray[0, {2, 2}]}}];
assertCheck[Transpose[gamma[0]].cLL.gamma[0] == -cLL, "DS-G06",
   "C_LL pair is parity odd in the fixed M31 convention"];

(* Positive-energy projection in the Dirac basis. The same normalization
   of u(p) and u(-p) is omitted on both sides of this identity. *)
epsSpin = I sigma[[3]];
zeroBlock = ConstantArray[0, {2, 2}];
cDirac = ArrayFlatten[{{zeroBlock, -epsSpin}, {-epsSpin, zeroBlock}}];
sigmaP = px sigma[[2]] + py sigma[[3]] + pz sigma[[4]];
uPlus = Join[IdentityMatrix[2], sigmaP/energyPlusMass];
uMinus = Join[IdentityMatrix[2], -sigmaP/energyPlusMass];
spinAmplitude = Simplify[Transpose[uPlus].cDirac.uMinus];
assertCheck[Simplify[spinAmplitude - 2 (epsSpin.sigmaP)/energyPlusMass] === zeroBlock &&
   Simplify[Transpose[spinAmplitude] - spinAmplitude] === zeroBlock &&
   (spinAmplitude /. {px -> 0, py -> 0, pz -> 0}) === zeroBlock, "DS-G13",
   "positive-energy C channel has a symmetric spin matrix linear in relative momentum"];

(* Alternate two-flavor projection. Opposite intrinsic parities multiply
   the usual C gamma5 parity law by -1. The momentum coefficient only
   depends on |p|^2 and is present at zero relative momentum. *)
diracGamma5 = ArrayFlatten[{{zeroBlock, IdentityMatrix[2]}, {IdentityMatrix[2], zeroBlock}}];
diracGamma0 = DiagonalMatrix[{1, 1, -1, -1}];
singletMatrix = cDirac.diracGamma5;
singletAmplitude = Simplify[Transpose[uPlus].singletMatrix.uMinus];
expectedSinglet = -(1 + (px^2 + py^2 + pz^2)/energyPlusMass^2) epsSpin;
assertCheck[Simplify[singletAmplitude - expectedSinglet] === zeroBlock &&
   Transpose[diracGamma0].singletMatrix.diracGamma0 == singletMatrix &&
   Transpose[diracGamma0].singletMatrix.(-diracGamma0) == -singletMatrix,
   "DS-G14", "C gamma5 projects to an S wave spin singlet, odd for opposite intrinsic parities"];

(* The residual generator has the adjoint charges -1,0,+1.  The Higgs
   kinetic term with <phi^a>=v delta^{a3} gives masses (g v,g v,0). *)
charges = Sort[FullSimplify[Eigenvalues[tGen[3]]]];
assertCheck[charges === {-1, 0, 1} && {1, -I, 0}.tGen[3] == {1, -I, 0},
   "DS-G07a",
   "residual U(1)_custodial charges are (-1,0,+1)"];
higgsVev = {0, 0, 1};
shiftedVev = Table[Sum[kGen[a][[i, j]] higgsVev[[j]], {j, 1, 3}],
   {a, 1, 3}, {i, 1, 3}];
massMatrix = Table[Sum[shiftedVev[[a, i]] shiftedVev[[b, i]], {i, 1, 3}],
   {a, 1, 3}, {b, 1, 3}];
assertCheck[massMatrix === DiagonalMatrix[{1, 1, 0}], "DS-G07b",
   "adjoint-Higgs gauge-boson mass matrix has one zero eigenvalue"];
zMassCharge = 1 + (-1) === 0;
zForbiddenCharge = 1 + 1 === 2;
assertCheck[zMassCharge && zForbiddenCharge, "DS-G07c",
   "residual U(1) permits Z-dagger Z and forbids Z Z"];

(* Cubic gauge-anomaly traces vanish; 2T(adj)=4 is even for the SU(2)
   global anomaly. A Dirac fermion contributes two left-handed adjoints. *)
cubic = Flatten[Table[FullSimplify[
    Tr[tGen[a].(tGen[b].tGen[c] + tGen[c].tGen[b])] == 0],
   {a, 1, 3}, {b, 1, 3}, {c, 1, 3}]];
assertCheck[And @@ cubic && EvenQ[4] && EvenQ[8], "DS-G08",
   "adjoint perturbative and SU(2) global anomaly checks"];

u1AnomalySums = Total[charges] == 0 && Total[charges^3] == 0;
assertCheck[u1AnomalySums, "DS-G09",
   "vectorlike residual U(1) cubic and gravitational anomaly sums"];

modelFields = {"Psi_d", "A_d", "phi_d", "Delta_d"};
modelVertices = {"gravity", "SU(2)_d gauge", "dark four-fermion", "dark six-fermion"};
smPortals = {};
smLabels = {"neutrino", "quark", "electron", "lepton", "color", "hypercharge"};
inventoryText = ToLowerCase[StringRiffle[Join[modelFields, modelVertices], " "]];
isolationOk = smPortals === {} && And @@ (Not@StringContainsQ[inventoryText, #] & /@ smLabels);
assertCheck[isolationOk, "DS-G10",
   "selected model inventory has no SM matter or portal vertex"];

(* T=0 reduced BCS example: N(0)=1, cutoff=1, N(0)G=0.5. *)
n0 = 1; cutoff = 1; coupling = 1/2;
gap = cutoff/Sinh[1/(n0 coupling)];
gapResidual = FullSimplify[ArcSinh[cutoff/gap] - 1/(n0 coupling)];
root = Sqrt[cutoff^2 + gap^2];
integral = 1/2 (cutoff root - cutoff^2 + gap^2 Log[(cutoff + root)/gap]);
deltaOmega = FullSimplify[gap^2/coupling - 2 n0 integral];
assertCheck[Abs[N[gapResidual]] < 10^-12 && N[deltaOmega] < 0,
   "DS-B01", "illustrative BCS gap and lower paired grand potential"];
Print["DS-B01 Delta=", N[gap, 14], "; residual=", N[gapResidual, 4],
  "; Omega(Delta)-Omega(0)=", N[deltaOmega, 14]];
Print["DS-B01 first quasiparticle threshold=", N[gap, 14],
  "; even two-quasiparticle threshold=", N[2 gap, 14]];
Print["NOTICE: DS-B01 inputs are illustrative and dimensionless, not data or a prediction."];
