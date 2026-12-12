(* DS-G98f. Verify the signed coframe minors by differentiating the
   exact inverse-coframe contractions over rational arithmetic. *)
e0 = {{13/10, 0, 0, 0}, {0, 11/10, 1/5, 3/10},
      {0, 1/10, 19/20, -1/10}, {0, -1/5, 1/20, 6/5}};
ee = e0 + {{0, b1, b2, b3}, {0, 0, 0, 0}, {0, 0, 0, 0}, {0, 0, 0, 0}};
pairs = Subsets[Range[4], {2}];
curv = Table[Sin[1 + 7 (i-1) + 2 (j-1)], {i,6}, {j,6}];
ii = Inverse[ee];
phase = Total[Flatten@Table[With[{m=pairs[[p,1]],n=pairs[[p,2]],
   a=pairs[[r,1]],b=pairs[[r,2]]},
    Det[ee] curv[[p,r]] (ii[[m,a]]ii[[n,b]]-ii[[m,b]]ii[[n,a]])],
   {p,6},{r,6}]];
coef = FullSimplify[Table[D[phase,z],{z,{b1,b2,b3}}]];
Print["Coframe shift coefficient: ",N[coef,14]];
If[!TrueQ[Max[Abs[N[coef]-{-0.115370505262,0.757894717419,-0.436755838567}]]<10^-11],Exit[1]];
If[!TrueQ[And@@Flatten[Table[D[coef[[j]],z]==0,{j,3},{z,{b1,b2,b3}}]]],Exit[2]];

(* Build the derivative independently as a matrix of periodic shifts.
   Discrete covariant curl is linearized at identity transport. *)
mat[n_,vary_] := Module[{v=n^4,idx,shift,b,coef,matrices},
 idx[x_] := 1 + x.{1,n,n^2,n^3};
 shift[mu_] := SparseArray[Table[{x+1,idx[Mod[
   Reverse[IntegerDigits[x,n,4]]+UnitVector[4,mu],n]]}->1,{x,0,v-1}],{v,v}]
      - IdentityMatrix[v,SparseArray];
 b[k_] := SparseArray[Band[{1,1}]->Table[If[vary&&Mod[x,n]==1,k,1],{x,0,v-1}],{v,v}];
 coef[i_,j_,k_] := Signature[{i,j,k}];
 matrices=Table[If[mu==0,-Sum[coef[i,j,k] b[k].shift[i+1],{i,3}],
   coef[mu,j,k] b[k].shift[1]],{j,3},{mu,0,3},{k,3}];
 ArrayFlatten[Map[Flatten[#,1]&,matrices]]
 ];
Do[
 ranks=Table[MatrixRank[mat[n,vary]],{vary,{False,True}}];
 If[ranks=!={3n^4-n^3-2,3n^4},Exit[3]];
 Print["Linear size and ranks: ",{n,ranks}],
 {n,{2,3}}];
