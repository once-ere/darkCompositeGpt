(* Reference transformations in a noncoordinate frame and a coordinate patch. *)
check[id_, yes_, note_] := If[TrueQ[yes], Print[id <> " " <> note <> ": PASS"],
  Print[id <> " " <> note <> ": FAIL"]; Exit[1]];
zero[expr_] := And @@ ((Cancel[Together[#]] === 0 &) /@ Flatten[expr]);
coords = {t,x,y,z};
oldFrame = DiagonalMatrix[{1,1+t,1,1}];
dirVec[field_,i_,fun_] := field[[i]].Table[D[fun,coords[[k]]],{k,4}];
bracket[field_,i_,j_] := Table[dirVec[field,i,field[[j,k]]] -
  dirVec[field,j,field[[i,k]]],{k,4}];
oldY = Table[bracket[oldFrame,i,j].Inverse[oldFrame],{i,4},{j,4}];
oneShear[f_] := ReplacePart[IdentityMatrix[4],{2,1}->f];
curl[g_,a_,i_,j_] := dirVec[oldFrame,i,g[[a,j]]] - dirVec[oldFrame,j,g[[a,i]]];
frameAudit[g_,expectedCurl_] := Module[{h,newFrame,newY,homogeneous,extra},
  h = Inverse[g];
  newFrame = Transpose[h].oldFrame;
  newY = Table[bracket[newFrame,i,j].Inverse[newFrame],{i,4},{j,4}];
  homogeneous = Table[Total[Flatten[Table[
    h[[a,i]] h[[b,j]] g[[k,c]] oldY[[a,b,c]],{a,4},{b,4},{c,4}]]],
    {i,4},{j,4},{k,4}];
  extra = Table[-Total[Flatten[Table[
    h[[a,i]] h[[b,j]] curl[g,k,a,b],{a,4},{b,4}]]],{i,4},{j,4},{k,4}];
  Det[g] === 1 && zero[newY-homogeneous-extra] && zero[extra] === !expectedCurl
];
check["L-D37", frameAudit[oneShear[t^2],False] && frameAudit[oneShear[x],True],
  "unit-determinant shear and curl term in the frame bracket"];

(* A nonlinear Jacobian on an independent coordinate patch. The new
   derivative is expressed in old coordinates by the inverse Jacobian. *)
g = oneShear[2 t];
h = Inverse[g];
gam = Table[a-b+2 k,{a,4},{b,4},{k,4}];
newGamma = Table[Total[Table[h[[b,j]] (
    Total[Flatten[Table[h[[a,i]] gam[[a,b,k]] g[[r,k]],{a,4},{k,4}]]] +
    Total[Table[g[[r,a]] D[h[[a,i]],coords[[b]]],{a,4}]]),{b,4}]],
  {i,4},{j,4},{r,4}];
v = {1+t x,x^2+y,2+z t,3+t};
vp = g.v;
oldDv = Table[D[v[[k]],coords[[b]]] + gam[[All,b,k]].v,{b,4},{k,4}];
newDv = Table[Total[Table[h[[b,j]] D[vp[[r]],coords[[b]]],{b,4}]] +
  newGamma[[All,j,r]].vp,{j,4},{r,4}];
tNew = Table[newGamma[[i,j,r]]-newGamma[[j,i,r]],{i,4},{j,4},{r,4}];
tFromOld = Table[Total[Flatten[Table[h[[a,i]] h[[b,j]] g[[r,k]] *
   (gam[[a,b,k]]-gam[[b,a,k]]),{a,4},{b,4},{k,4}]]],{i,4},{j,4},{r,4}];
check["L-D38", zero[newDv-Transpose[h].oldDv.Transpose[g]] && zero[tNew-tFromOld]
  && D[h[[2,1]],t] === -2,
  "affine connection and torsion law under a nonlinear coordinate shear"];
