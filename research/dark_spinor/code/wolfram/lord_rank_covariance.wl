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
