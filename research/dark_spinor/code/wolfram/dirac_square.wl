(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/dirac_square.wl
   Compare stdout with results/dirac_square_wolfram.txt. *)
(* Check the +2 eta Clifford convention for nonzero curvature and gauge
   strength. R^a_{bcd} acts on upper vectors in the order [nabla_c,nabla_d]. *)
check[id_, ok_, msg_] := If[TrueQ[ok], Print[id <> " " <> msg <> ": PASS"],
  Print[id <> ": FAIL"]; Exit[1]];
one = IdentityMatrix[2]; zero = ConstantArray[0,{2,2}];
pauli = {{{0,1},{1,0}},{{0,-I},{I,0}},{{1,0},{0,-1}}};
gamma = Prepend[(ArrayFlatten[{{zero,#},{-#,zero}}] & /@ pauli),
  ArrayFlatten[{{zero,one},{one,zero}}]];
comm[a_, b_] := a.b-b.a;
biv[a_, b_] := comm[gamma[[a]],gamma[[b]]]/2;
eta = {1,-1,-1,-1};
pairs = Subsets[Range[4],{2}];
wedge[pair_, a_, b_] :=
  KroneckerDelta[pair[[1]],a] KroneckerDelta[pair[[2]],b] -
  KroneckerDelta[pair[[1]],b] KroneckerDelta[pair[[2]],a];

(* Construct a tensor with the algebraic Riemann symmetries from two
   bivectors and remove the completely antisymmetric part before
   contracting the Clifford products. *)
curvatureCheck[i_, j_] := Module[{raw, rr, rc, contracted, bianchi},
  raw[a_,b_,c_,d_] := wedge[i,a,b] wedge[j,c,d]+wedge[j,a,b] wedge[i,c,d];
  rr[a_,b_,c_,d_] := 2raw[a,b,c,d]-raw[a,c,d,b]-raw[a,d,b,c];
  rc = Sum[eta[[a]] eta[[b]] rr[a,b,a,b],{a,4},{b,4}];
  contracted = Total[Flatten[Table[rr[a,b,c,d] biv[c,d].biv[a,b],
      {a,4},{b,4},{c,4},{d,4}],3]];
  bianchi = Flatten[Table[rr[a,b,c,d]+rr[a,c,d,b]+rr[a,d,b,c],{a,4},{b,4},{c,4},{d,4}]];
  contracted == -2rc IdentityMatrix[4] && bianchi === ConstantArray[0,256]
];
pairIndices = Select[Tuples[Range[6],2], #[[1]]<=#[[2]] &];
check["L-D22", And @@ (curvatureCheck[pairs[[#[[1]]]],pairs[[#[[2]]]]] & /@ pairIndices),
  "all projected algebraic curvature generators give -R/4 in the Dirac square"];

t[a_] := Table[-I Signature[{a,b,c}],{b,3},{c,3}];
(* The gauge curvature acts on the separate internal factor, so the spin
   block enters as an identity matrix. *)
gauge = KroneckerProduct[IdentityMatrix[4],comm[-I g mass1 t[1],-I g mass2 t[2]]];
expected = -I g^2 mass1 mass2 KroneckerProduct[IdentityMatrix[4],t[3]];
check["L-D23", Simplify[gauge-expected] === ConstantArray[0,{12,12}] &&
  (biv[2,3]-biv[3,2])/2 == biv[2,3],
  "noncommuting gauge witness gives the -i g gamma^{mu nu} F_mu nu /2 sign"];
