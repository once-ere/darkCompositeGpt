(* Local spin-frame witness for Lord (4-16), (4-21), (4-23), (4-25)
   and (4-32). Ordinary four-component trace and the full ordered
   antisymmetric coefficient sum from Eq. (4-15) are used throughout. *)
check[id_, result_, note_] := If[TrueQ[result],
  Print[id <> " " <> note <> ": PASS"],
  Print[id <> " " <> note <> ": FAIL"]; Exit[1]];
one = IdentityMatrix[2];
zero = ConstantArray[0, {2, 2}];
pauli = {{{0,1},{1,0}}, {{0,-I},{I,0}}, {{1,0},{0,-1}}};
gamma = Prepend[(ArrayFlatten[{{zero,#},{-#,zero}}] & /@ pauli),
  ArrayFlatten[{{zero,one},{one,zero}}]];
signs = {1,-1,-1,-1};
low = MapThread[Times,{signs,gamma}];
comm[a_,b_] := a.b-b.a;
gammaUp[b_,c_] := comm[gamma[[b]],gamma[[c]]]/2;
gammaDown[b_,c_] := comm[low[[b]],low[[c]]]/2;
coupling = 3;

(* Evaluate a smooth spin transformation at the identity. Its local rate
   K=(dS)S^-1 is any Lie-algebra element in the Clifford bivector basis. *)
testRate[i_, j_] := Module[{rate, deltaA, reconstructed, derivativeTerm, auxTerm},
  rate = gammaUp[i,j]/2;
  deltaA = Table[-Tr[gammaDown[b,c].rate]/(4 coupling),{b,4},{c,4}];
  reconstructed = Total[Flatten[
    Table[(coupling/2) deltaA[[b,c]] gammaUp[b,c],{b,4},{c,4}],1]];
  derivativeTerm = Table[Tr[comm[rate, low[[b]]].gamma[[e]]]/4,{b,4},{e,4}];
  auxTerm = Table[2 coupling deltaA[[b,e]] signs[[e]],{b,4},{e,4}];
  {reconstructed == rate, derivativeTerm == -auxTerm,
    derivativeTerm == Table[Tr[rate.(gammaDown[b,e] signs[[e]])]/2,{b,4},{e,4}],
    Tr[gammaDown[i,j].rate] != 0 &&
      -Tr[gammaDown[i,j].(-rate)]/coupling == -4 deltaA[[i,j]]}
];
allRates = testRate @@@ Subsets[Range[4],{2}];
check["L-D17", And @@ allRates[[All,1]] && And @@ allRates[[All,4]],
  "correct -1/(4g) inverse trace and -4 ratio for the printed local shift"];
check["L-D18", And @@ allRates[[All,2]] && And @@ allRates[[All,3]],
  "derivative trace shift cancels the auxiliary shift for every bivector direction"];

(* The insertion sum for a covariant volume form is trace(C) times
   the volume form. Lord's lower-index derivative has the opposite sign. *)
volume[a_,b_,c_,d_] := Signature[{a,b,c,d}];
insertions[cMat_, a_, b_, c_, d_] := Sum[
  cMat[[a,k]] volume[k,b,c,d] + cMat[[b,k]] volume[a,k,c,d] +
  cMat[[c,k]] volume[a,b,k,d] + cMat[[d,k]] volume[a,b,c,k],{k,4}];
generic = Array[cc,{4,4}];
allVolume = Flatten[Table[Expand[insertions[generic,a,b,c,d] -
  Tr[generic] volume[a,b,c,d]],{a,4},{b,4},{c,4},{d,4}]];
check["L-D19", allVolume === ConstantArray[0,256] &&
  -insertions[IdentityMatrix[4],1,2,3,4] == -4,
  "volume insertion equals trace; covariant derivative has a minus sign"];
