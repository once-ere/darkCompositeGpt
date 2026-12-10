(* Symbolic sourced trace and Weyl subtraction in Lord's contraction. *)
check[id_, yes_, note_] := If[TrueQ[yes], Print[id <> " " <> note <> ": PASS"],
  Print[id <> " " <> note <> ": FAIL"]; Exit[1]];
zero[a_] := And@@((Expand[#]===0&) /@ Flatten[{a}]);
sgn={1,-1,-1,-1}; metric=DiagonalMatrix[sgn];
g[a_,b_] := metric[[a,b]];
j=Table[js[Min[a,b],Max[a,b]],{a,4},{b,4}];
jtr=Tr[metric.j];
source[a_,b_,c_,d_,jj_] := g[a,c] jj[[b,d]]-g[b,c] jj[[a,d]]+
  g[b,d] jj[[a,c]]-g[a,d] jj[[b,c]];
bad[a_,b_,c_,d_] := g[a,c] j[[b,d]]-g[b,c] j[[a,d]]+
  g[b,d] j[[a,c]]-g[b,d] j[[b,c]];
good=Table[source[a,b,c,d,j],{a,4},{b,4},{c,4},{d,4}];
check["L-D52",zero[Table[good[[a,b,c,d]]+good[[a,b,d,c]],{a,4},{b,4},{c,4},{d,4}]] &&
  !zero[bad[1,2,2,2]] &&
  zero[Table[Total[Table[sgn[[c]] good[[c,a,b,c]],{c,4}]]+
    2 j[[a,b]]+g[a,b] jtr,{a,4},{b,4}]],
  "corrected source tensor preserves curvature symmetries and yields (5-22)"];

curv=q^2 good/2;
ric=Table[Total[Table[sgn[[c]] curv[[c,a,b,c]],{c,4}]],{a,4},{b,4}];
proj=Table[Total[Table[sgn[[c]] curv[[c,a,c,b]],{c,4}]],{a,4},{b,4}];
scalar=Tr[metric.ric];
weyl=Table[curv[[a,b,c,d]] + source[a,b,c,d,ric]/2 -
  scalar (g[a,c]g[b,d]-g[a,d]g[b,c])/6,{a,4},{b,4},{c,4},{d,4}];
check["L-D53",zero[ric+q^2 (j+metric jtr/2)]&&zero[ric+proj]&&
  zero[ric-metric scalar/2+q^2(j-metric jtr)]&&zero[weyl],
  "trace reversal, project Ricci sign and Weyl subtraction agree with (5-23), (5-24), (5-28) and (5-29)"];

(* A generic third-order metric jet in normal coordinates. *)
third[a_,b_,i_,j_,k_] := (a+b)^2 (i+j+k)^2 + a b i j k;
rd[a_,b_,c_,d_,e_] := (third[a,d,b,c,e]+third[b,c,a,d,e]-
  third[b,d,a,c,e]-third[a,c,b,d,e])/2;
dric[a_,b_,e_] := Total[Table[sgn[[r]] rd[r,a,b,r,e],{r,4}]];
ldiv[b_,c_,d_] := Total[Table[sgn[[a]] rd[a,b,c,d,a],{a,4}]];
check["L-D54",zero[Table[ldiv[b,c,d]-dric[c,b,d]+dric[d,b,c],{b,4},{c,4},{d,4}]] &&
  !zero[Table[ldiv[b,c,d],{b,4},{c,4},{d,4}]],
  "first curvature jets satisfy Lord's contracted Bianchi sign (5-26)"];

(* Source from a divergence-free tensor jet with a varying trace. *)
tj=Table[KroneckerDelta[a,b] (KroneckerDelta[a,1] KroneckerDelta[e,3]+
    4 KroneckerDelta[a,3] KroneckerDelta[e,1]),{e,4},{a,4},{b,4}];
tracej[e_] := Tr[metric.tj[[e]]];
jd=Table[tj[[e]]-metric tracej[e]/3,{e,4}];
djt[e_] := Tr[metric.jd[[e]]];
rj[a_,b_,e_] := -q^2 (jd[[e,a,b]]+g[a,b] djt[e]/2);
divB[b_,c_,d_] := 2 (rj[c,b,d]-rj[d,b,c])/q;
divQ[b_,c_,d_] := q Total[Table[sgn[[a]] source[a,b,c,d,jd[[a]]],{a,4}]];
wanted=Table[q (jd[[c,d,b]]-jd[[d,c,b]]),{b,4},{c,4},{d,4}];
check["L-D55",zero[Table[Total[Table[sgn[[a]] jd[[a,a,b]],{a,4}]]-djt[b],{b,4}]] &&
  zero[Table[divB[b,c,d]-divQ[b,c,d],{b,4},{c,4},{d,4}]-wanted] && !zero[wanted],
  "trace-reversed conservation and source curl agree with (5-25) and (5-27)"];
