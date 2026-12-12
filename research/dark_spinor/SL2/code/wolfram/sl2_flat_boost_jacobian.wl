(* DS-G98i. Check the Lorentz adjoint signs directly using matrices,
   and assemble the exact limiting normal derivative. *)
boost[a_] := SparseArray[{{1,a+1}->1,{a+1,1}->1},{4,4}];
rot[a_] := Module[{i=2+Mod[a,3],j=2+Mod[a+1,3]},
 SparseArray[{{i,j}->1,{j,i}->-1},{4,4}]];
long=IdentityMatrix[4];
long[[1;;2,1;;2]]={{Cosh[r],Sinh[r]},{Sinh[r],Cosh[r]}};
If[!TrueQ[FullSimplify[
 long.boost[2].Inverse[long]==Cosh[r] boost[2]+Sinh[r] rot[3] &&
 long.boost[3].Inverse[long]==Cosh[r] boost[3]-Sinh[r] rot[2],r>=0]],Exit[1]];

(* Block rows use periodic shift matrices in component-major ordering.
   At infinite rapidity tG uses only the boosted forward spatial link. *)
normal[n_] := Module[{v=n^4,state=27,idx,s,diag,b,c,g,h,last,zz,id},
 idx[x_] := 1+x.{1,n,n^2,n^3};
 s[mu_] := s[mu]=SparseArray[Table[{x+1,idx[Mod[
  Reverse[IntegerDigits[x,n,4]]+UnitVector[4,mu],n]]}->1,{x,0,v-1}],{v,v}];
 diag=Table[Table[state=Mod[1664525 state+1013904223,2^32];
   4+Mod[state,3],{9}][[{1,5,9}]],{v}];
 b[i_] := b[i]=SparseArray[Band[{1,1}]->diag[[All,i]],{v,v}];
 c[i_,j_,k_] := Signature[{i,j,k}] b[k];
 zz=SparseArray[{}, {v,v}]; id=IdentityMatrix[v,SparseArray];
 g=Table[If[mu==0,zz,
   Switch[a,1,zz,2,c[mu,j,3],3,-c[mu,j,2],4,zz,5,c[mu,j,2],6,c[mu,j,3]].s[1]/2],
   {j,3},{mu,0,3},{a,6}];
 h=Table[If[mu==0||a<=3,zz,Sum[c[i,mu,a-3].(s[i+1]-id),{i,3}]],
   {mu,0,3},{a,6}];
 last=Table[
   Which[
    mu==0&&j==1,b[2].b[3].(id-s[2]),
    mu==0&&MemberQ[{2,6},j],If[j==2,1,-1] b[1].b[3].(id-s[3]),
    mu==0&&MemberQ[{3,5},j],b[1].b[2].(id-s[4]),
    mu==1&&j==1,b[2].b[3].(s[1]-id),
    mu==2&&MemberQ[{2,6},j],-If[j==2,1,-1] b[1].b[3],
    mu==3&&MemberQ[{3,5},j],-b[1].b[2],
    True,zz],{mu,0,3},{j,6}];
 ArrayFlatten[Map[Flatten[#,1]&,Join[g,{h,last}]]]
 ];
m=normal[2];
If[MatrixRank[m]!=80,Exit[2]];
value=N[Log[Det[m.Transpose[m]]]/2,16];
Print["Exact limiting rank: ",MatrixRank[m],"; log rescaled Jacobian: ",value];
