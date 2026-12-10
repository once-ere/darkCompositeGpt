(* Check local spin and fixed frame rotations on a rank-two Dirac field. *)
check[id_, yes_, note_] := If[TrueQ[yes], Print[id <> " " <> note <> ": PASS"],
  Print[id <> " " <> note <> ": FAIL"]; Exit[1]];
zero[z_] := And@@((Expand[#]===0&) /@ Flatten[{z}]);
comm[a_,b_] := a.b-b.a;
id=IdentityMatrix[2]; zz=0 id;
pauli={{{0,1},{1,0}},{{0,-I},{I,0}},{{1,0},{0,-1}}};
g=Prepend[(ArrayFlatten[{{zz,#},{-#,zz}}]& /@ pauli),ArrayFlatten[{{zz,id},{id,zz}}]];
n={{0,1},{0,0}};
s=ArrayFlatten[{{id+x n,zz},{zz,id-x Transpose[n]}}];
si=Inverse[s];
u=DiagonalMatrix[{-I,I}];
l0=ArrayFlatten[{{u,zz},{zz,u}}];
l=s.l0.si;
li=Inverse[l];
local=Table[s.g[[a]].si,{a,4}];
fl={1,-1,-1,1};
localNew=Table[fl[[a]] l.local[[a]].li,{a,4}];
check["L-D44",zero[localNew-local] && !zero[D[l,x]],
  "local Clifford basis and fixed Lorentz rotation satisfy (4-8) and (4-22)"];

value=Table[1+a+b+a b+x(a-b)^2,{a,4},{b,4}];
connection=s.(comm[g[[1]],g[[4]]]/4).si;
der[v_,dv_,c_] := dv-c.v-v.Transpose[c];
vp=l.value.Transpose[l];
cp=-(l.connection.li + D[l,x].li);
dvp=-D[vp,x];
want=-l.der[value,D[value,x],connection].Transpose[l];
check["L-D45",zero[der[vp,dvp,cp]-want] &&
  !zero[dvp+l.D[value,x].Transpose[l]] &&
  !zero[dvp-cp.vp-want],
  "local rank-two derivative needs both connection insertions and the frame sign"];

gamma5=I g[[1]].g[[2]].g[[3]].g[[4]];
check["L-D46",zero[l.gamma5.li-gamma5],
  "rank-two spin similarity preserves chirality"];

(* The derivative frame is also rotated, with d'_1=-d_1 in zero-based
   labels. Recover auxiliaries and compare the trace at each bivector. *)
signMetric={1,-1,-1,-1};
lower=Table[signMetric[[b]] local[[b]],{b,4}];
lowerP=Table[signMetric[[b]] localNew[[b]],{b,4}];
biv[c_,a_,b_] := comm[c[[a]],c[[b]]]/2;
rate=-D[l,x].li;
factor[b_,e_] := -fl[[b]] fl[[e]];
aux[b_,e_] := -Tr[biv[lower,b,e].connection]/4;
auxP[b_,e_] := -Tr[biv[lowerP,b,e].cp]/4;
trace0[b_,e_] := Tr[D[lower[[b]],x].local[[e]]]/4;
traceP[b_,e_] := -Tr[D[lowerP[[b]],x].localNew[[e]]]/4;
check["L-D47", zero[Table[
  auxP[b,e]-factor[b,e] aux[b,e]+Tr[biv[lowerP,b,e].rate]/4,
  {b,4},{e,4}]] && zero[Table[
  traceP[b,e]-factor[b,e] trace0[b,e]-Tr[rate.comm[lowerP[[b]],localNew[[e]]]]/4,
  {b,4},{e,4}]] && zero[Table[
  2 signMetric[[e]] auxP[b,e]+traceP[b,e]-
    factor[b,e] (2 signMetric[[e]] aux[b,e]+trace0[b,e]),{b,4},{e,4}]],
  "combined frame and spin transformation cancels the two connection shifts"];

(* Check the six normalized generators in the moving Weyl frame. *)
sigma=Table[local[[a,1;;2,3;;4]],{a,4}];
bar=Table[local[[a,3;;4,1;;2]],{a,4}];
generator[a_,b_] := comm[local[[a]],local[[b]]]/4;
check["L-D50",zero[Table[
  generator[a,b][[1;;2,1;;2]]-(sigma[[a]].bar[[b]]-sigma[[b]].bar[[a]])/4,
  {a,4},{b,4}]] && zero[Table[
  comm[generator[a,b],lower[[c]]]-
  (KroneckerDelta[b,c] local[[a]]-KroneckerDelta[a,c] local[[b]]),
  {a,4},{b,4},{c,4}]], "local Weyl generators have the Clifford normalization of (4-9)"];

(* Use a symmetric nonzero point jet satisfying a massive bare BW equation
   before the transformation, then evaluate it after the transformation. *)
m=2;
p0=DiagonalMatrix[{1,2,-2,-1}];
p1=-m g[[2]].p0;
vpoint=(l.p0.Transpose[l])/.x->0;
dpoint=(-D[l.(p0+x p1).Transpose[l],x])/.x->0;
gpoint=localNew[[2]]/.x->0;
apoint=rate/.x->0;
check["L-D51",zero[p0-Transpose[p0]] && zero[p1-Transpose[p1]] &&
  zero[g[[2]].p1-m p0] && !zero[gpoint.dpoint-m vpoint] &&
  zero[gpoint.der[vpoint,dpoint,apoint]-m vpoint],
  "corrected derivative preserves a rank-two BW equation with nonzero mass"];
