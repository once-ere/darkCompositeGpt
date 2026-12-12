(* DS-G98g. Independently assemble a joint derivative from shift
   matrices, then test the complex lapse denominator directly. *)
mat[n_,vary_] := Module[{v=n^4,idx,d,state=If[Environment["SL2_RADIAL_WITNESS"]==="1",27,26],mats,b,c,g,h},
 idx[x_] := 1+x.{1,n,n^2,n^3};
 d[mu_] := d[mu]=SparseArray[Table[{x+1,idx[Mod[
   Reverse[IntegerDigits[x,n,4]]+UnitVector[4,mu],n]]}->1,{x,0,v-1}],{v,v}]
      - IdentityMatrix[v,SparseArray];
 mats=Table[Table[
   state=Mod[1664525 state+1013904223,2^32];
   If[a==k,If[vary,4+Mod[state,3],1],0],{a,3},{k,3}],{v}];
 b[a_,k_] := b[a,k]=SparseArray[Band[{1,1}]->mats[[All,a,k]],{v,v}];
 c[i_,j_,a_] := Sum[Signature[{i,j,k}] b[a,k],{k,3}];
 g=Table[If[mu==0,-Sum[c[i,j,a].d[i+1],{i,3}],c[mu,j,a].d[1]],{j,3},{mu,0,3},{a,3}];
 h=Table[If[mu==0,SparseArray[{}, {v,v}],Sum[c[i,mu,a].d[i+1],{i,3}]],{mu,0,3},{a,3}];
 ArrayFlatten[Map[Flatten[#,1]&,Append[g,h]]]
 ];
Do[
 ranks=Table[MatrixRank[mat[n,vary]],{vary,{False,True}}];
 If[ranks=!={3(n^4-1),4n^4},Exit[1]];
 Print["Linear size and joint ranks: ",{n,ranks}],{n,{2,3}}];

(* Check the positive-lapse half-line against a direct integral in y.
   The sign of the imaginary part detects the contour orientation. *)
test[y_] := Exp[-y^2/2] (1+y/4);
Do[
 value=NIntegrate[6 test[y]/(y+I delta)^4,{y,-Infinity,0,Infinity},
     WorkingPrecision->28,AccuracyGoal->13,PrecisionGoal->13];
 transformed=Sqrt[2 Pi] NIntegrate[s^3 Exp[-delta s-s^2/2](1+I s/4),{s,0,Infinity},
     WorkingPrecision->28,PrecisionGoal->14];
 If[Abs[value-transformed]>10^-11,Exit[2]];
 Print["Lapse damping and test value: ",{delta,N[value,15]}],
 {delta,{1/20,1/5,1/2}}];
Print["Zero-damping limit: ",N[2 Sqrt[2 Pi]+3 Pi I/4,15]];
