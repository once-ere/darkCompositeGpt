(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/lord_bw_jets.wl
   Compare stdout with results/lord_bw_jets_wolfram.txt. *)
(* Real first-jet comparison for symmetric positive-chirality BW spinors.
   MatrixRank is exact on the Gaussian-integer coefficient matrices. *)
check[id_, yes_, note_] := If[TrueQ[yes], Print[id <> " " <> note <> ": PASS"],
  Print[id <> " " <> note <> ": FAIL"]; Exit[1]];
zero[a_] := And@@((#===0&) /@ Flatten[{a}]);
g0=IdentityMatrix[2]; z0=0 g0;
sig={1,-1,-1,-1};
pauli={{{0,1},{1,0}},{{0,-I},{I,0}},{{1,0},{0,-1}}};
gam=Prepend[(ArrayFlatten[{{z0,#},{-#,z0}}]& /@ pauli),ArrayFlatten[{{z0,g0},{g0,z0}}]];
low=Table[sig[[a]] gam[[a]],{a,4}];
charge=I gam[[3]].gam[[1]];
(* Lower Lorentz indices before taking the Clifford commutator. The last
   two rows and columns select the positive-chirality block used here. *)
pair=Table[(charge.(low[[a]].low[[b]]-low[[b]].low[[a]])/2)[[3;;4,3;;4]],{a,4},{b,4}];
tensor[2,k_,s_] := Table[Re[s Total[Flatten[Table[
   KroneckerDelta[i+j-2,k] pair[[a,b,i,j]],{i,2},{j,2}]]]],{a,4},{b,4}];
tensor[4,k_,s_] := Table[Re[s Total[Flatten[Table[
   KroneckerDelta[i+j+l+m-4,k] pair[[a,b,i,j]] pair[[c,d,l,m]],
   {i,2},{j,2},{l,2},{m,2}]]]],{a,4},{b,4},{c,4},{d,4}];
bwColumn[n_,der_,k_,s_] := Module[{raw},
  raw = Flatten[Table[s Total[Table[gam[[der,p,e+2]]
      KroneckerDelta[e+Total[tail]-n,k],{e,2}]],{p,2},{tail,Tuples[{1,2},n-1]}]];
  Join[Re[raw],Im[raw]]
];
comp[array_,slots_List] := Extract[array,slots];
divColumn[n_,der_,array_] := Table[
   sig[[der]] comp[array,Prepend[tail,der]],{tail,Tuples[Range[4],n-1]}];
curlColumn[n_,der_,array_] := Flatten[Table[
  KroneckerDelta[a,der] comp[array,Join[{b,c},tail]] +
  KroneckerDelta[b,der] comp[array,Join[{c,a},tail]] +
  KroneckerDelta[c,der] comp[array,Join[{a,b},tail]],
  {a,4},{b,4},{c,4},{tail,Tuples[Range[4],n-2]}]];
(* Treat the real and imaginary first derivatives as independent columns.
   Compare row-space dimensions of the separate constraints and their
   stacked maps. *)
mapRanks[n_] := Module[{basis,bw,div,curl,both},
  basis=Flatten[Table[tensor[n,k,s],{k,0,n},{s,{1,I}}],1];
  If[MatrixRank[Flatten /@ basis]=!=2(n+1),Exit[1]];
  If[n==4,
    If[!zero[Table[With[{ta=basis[[i]]},
      Table[ta[[a,b,c,d]]-ta[[c,d,a,b]],{a,4},{b,4},{c,4},{d,4}]],
      {i,Length[basis]}]],Exit[1]];
    If[!zero[Table[With[{ta=basis[[i]]},
      Table[ta[[a,b,c,d]]+ta[[b,c,a,d]]+ta[[c,a,b,d]],{a,4},{b,4},{c,4},{d,4}]],
      {i,Length[basis]}]],Exit[1]];
    If[!zero[Table[With[{ta=basis[[i]]},
      Table[Total[Table[sig[[a]] ta[[a,b,a,d]],{a,4}]],{b,4},{d,4}]],
      {i,Length[basis]}]],Exit[1]];
  ];
  bw=Flatten[Table[bwColumn[n,mu,k,s],{mu,4},{k,0,n},{s,{1,I}}],2];
  div=Flatten[Table[divColumn[n,mu,ta],{mu,4},{ta,basis}],1];
  curl=Flatten[Table[curlColumn[n,mu,ta],{mu,4},{ta,basis}],1];
  both=MapThread[Join,{div,curl}];
  MatrixRank /@ {bw,div,curl,both,MapThread[Join,{bw,both}]}
];
check["L-D48",mapRanks[4]==={16,16,16,16,16},
  "spin-two Weyl BW, divergence and cyclic jet kernels all agree"];
check["L-D49",mapRanks[2]==={8,4,4,8,8},
  "spin-one BW jet kernel equals divergence and closure together"];
