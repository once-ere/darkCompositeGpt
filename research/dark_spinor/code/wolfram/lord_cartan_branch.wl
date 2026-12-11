(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/lord_cartan_branch.wl
   Compare stdout with results/lord_cartan_branch_wolfram.txt. *)
(* Cartan subalgebra, Palatini torsion equation and relative action signs. *)
check[id_,ok_,desc_] := If[TrueQ[ok],Print[id<>" "<>desc<>": PASS"],
  Print[id<>" "<>desc<>": FAIL"];Exit[1]];
zero[x_] := AllTrue[Flatten[x], Expand[#]===0&];
one=IdentityMatrix[2]; zz=0 one;
p=Prepend[PauliMatrix /@ Range[3],one];
sgn={1,-1,-1,-1};
eta=DiagonalMatrix[sgn];
block[a_,b_,c_,d_] := ArrayFlatten[{{a,b},{c,d}}];
gamma=Table[block[zz,p[[a]],sgn[[a]]p[[a]],zz],{a,4}];
comm[a_,b_] := a.b-b.a;
m[a_,b_] := comm[gamma[[a]],gamma[[b]]]/4;
(* The four off-diagonal translation matrices are tested together with the
   Lorentz bivector generators. Their commutator sign depends on the
   choice k. *)
trans[a_,k_] := I block[zz,p[[a]],k sgn[[a]]p[[a]],zz]/2;
J=gamma[[1]];
check["DS-G19", zero[Table[ConjugateTranspose[trans[a,k]].J+J.trans[a,k],
  {k,{-1,1}},{a,4}]] &&
  zero[Table[comm[trans[a,k],trans[b,k]]+k m[a,b],{k,{-1,1}},{a,4},{b,4}]] &&
  zero[Table[comm[m[a,b],trans[c,k]]-eta[[b,c]] trans[a,k]+eta[[a,c]] trans[b,k],
    {k,{-1,1}},{a,4},{b,4},{c,4}]],
  "both Cartan subalgebras close with the predicted tetrad bracket inside SU(2,2)"];

pairs=Subsets[Range[4],{2}]; triples=Subsets[Range[4],{3}];
(* Assemble the linear torsion equations indexed by a Lorentz pair and a
   frame component. Full rank means there is no nonzero solution of this
   homogeneous system. *)
rankMatrix=Flatten[Table[Sum[Signature[Join[ab,{c,d}]] Signature[Join[{c},ij,{t}]]
    Signature[Join[h,{t}]],{c,4},{t,4}],
    {ab,pairs},{h,triples},{d,4},{ij,pairs}],{{1,2},{3,4}}];
check["DS-G20",Dimensions[rankMatrix]==={24,24} && MatrixRank[rankMatrix]===24,
  "projected curvature variation imposes zero torsion for an invertible coframe"];

section[a_,b_] := r[Min[a,b],Max[a,b]];
perms=Permutations[Range[4]];
(* Compute the curvature contraction in a diagonal sectional example,
   including every oriented permutation explicitly. *)
curv[t_] := Total[((section[#[[1]],#[[2]]]-t)(section[#[[3]],#[[4]]]-t))& /@ perms];
ricci=2 Total[(section@@#)& /@ pairs];
check["DS-G21", Expand[curv[z]-curv[0]+4 z ricci-24 z^2]===0 &&
  Expand[(curv[z]-curv[0])/(4 z)+ricci-6 z]===0,
  "curvature-square action gives the project Einstein term and a normalized cosmological term"];
