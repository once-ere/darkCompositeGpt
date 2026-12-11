(* From research/dark_spinor, run in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/dirac_torsion_pairing.wl
   Compare stdout with results/dirac_torsion_pairing_wolfram.txt. *)
(* Construct Dirac matrices in signature (+---). The independent connection
   difference has antisymmetry in its last two lowered indices. *)
id = IdentityMatrix[2];
zero = ConstantArray[0,{2,2}];
pauli = {{{0,1},{1,0}},{{0,-I},{I,0}},{{1,0},{0,-1}}};
gammas = Prepend[ArrayFlatten[{{zero,#},{-#,zero}}]& /@ pauli, ArrayFlatten[{{id,zero},{zero,-id}}]];
g5 = I (Dot @@ gammas);
eta = {1,-1,-1,-1};
slots = Select[Tuples[Range[4],3], #[[2]] < #[[3]]&];
vars = Array[zz,Length[slots]];
fullK = ConstantArray[0,{4,4,4}];
Do[
 {a,b,c} = slots[[j]];
 fullK[[a,b,c]] = vars[[j]];
 fullK[[a,c,b]] = -vars[[j]], {j,Length[slots]}];
(* Contract the two connection terms of the scalar curvature, then
   differentiate with respect to the independent entries to test the
   quadratic Hessian. *)
curvSq = Expand[Sum[
 eta[[a]] eta[[b]] eta[[f]]
   (fullK[[a,a,f]] fullK[[b,f,b]] - fullK[[b,a,f]] fullK[[a,f,b]]),
 {a,4},{b,4},{f,4}]];
hessian = Table[D[curvSq,left,right],{left,vars},{right,vars}];
If[MatrixRank[hessian] != 24, Print["Check failed: full Hessian rank"]; Exit[1]];
(* Restrict to the axial connection constructed with the alternating symbol.
   Compare both the curvature and the cubic Clifford product with their
   vector forms. *)
s = Array[sv,4];
axialK = Table[Sum[Signature[{a,b,c,d}] s[[d]],{d,4}],{a,4},{b,4},{c,4}];
axialSubs = Thread[vars -> (Extract[axialK,#]& /@ slots)];
sSquare = Total[eta s^2];
If[Expand[(curvSq /. axialSubs) - 6 sSquare] =!= 0, Print["Check failed: axial curvature restriction"]; Exit[1]];
spinK = Expand[I/4 Sum[axialK[[a,b,c]] gammas[[a]].gammas[[b]].gammas[[c]],{a,4},{b,4},{c,4}]];
axialMatrix = Expand[-3/2 Sum[eta[[a]] s[[a]] gammas[[a]].g5,{a,4}]];
If[spinK =!= axialMatrix, Print["Check failed: axial Clifford contraction"]; Exit[1]];
(* Extract the coefficient of the axial-current coupling by the Dirac trace.
   Check the proposed stationary connection in the full 24-component action. *)
current = Array[jv,4];
vertex = Expand[I/8 Sum[fullK[[a,b,c]]
    (gammas[[a]].gammas[[b]].gammas[[c]] - gammas[[a]].gammas[[c]].gammas[[b]]
    + gammas[[b]].gammas[[c]].gammas[[a]] - gammas[[c]].gammas[[b]].gammas[[a]])/2,
    {a,4},{b,4},{c,4}]];
currentL = Expand[Sum[Tr[vertex.g5.gammas[[a]]] eta[[a]] current[[a]]/4,{a,4}]];
lag = -curvSq/(2 kap) + currentL;
stationary = Thread[vars -> (Extract[axialK /. Thread[s -> -kap current/4],#]& /@ slots)];
If[Expand[(D[lag,#]& /@ vars) /. stationary] =!= ConstantArray[0,24], Print["Check failed: all 24 stationarity equations"]; Exit[1]];
If[Expand[(lag /. stationary) - 3 kap/16 Total[eta current^2]] =!= 0, Print["Check failed: eliminated axial contact"]; Exit[1]];
Print["DS-G47 full contorsion Hessian rank 24, R shift 6 S^2"];
Print["DS-G47 stationary S^a=-kappa A^a/4; effective L=(3kappa/16) A^2"];
sigmaSum = Sum[KroneckerProduct[pauli[[a]],pauli[[a]]],{a,3}];
singlet = {0,1,-1,0};
spinEigenvalues = Sort[Eigenvalues[Normal[sigmaSum]]];
If[Normal[sigmaSum.singlet] =!= -3 singlet || spinEigenvalues =!= {-3,1,1,1}, Print["Check failed: spin eigenvalues"]; Exit[1]];
Print["DS-G48 spin eigenvalues ", spinEigenvalues, "; singlet coefficient -9kappa/8"];
ratio = 27/(4 (1/10) Log[5]) (10^4/(12209 10^15))^2;
Print["DS-G49 contact strength ratio at k_F=m_Z=10 TeV: ", N[ratio,15]];
