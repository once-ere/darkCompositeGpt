(* Independently evaluate the constant-lapse benchmark using matrix inverses. *)
zero = ConstantArray[0, {2, 2}];
id = IdentityMatrix[2];
gam = Join[{ArrayFlatten[{{zero, id}, {id, zero}}]},
 Table[ArrayFlatten[{{zero, -I PauliMatrix[j]}, {I PauliMatrix[j], zero}}], {j, 1, 3}]];
m = 7/10;
p = {4/5, 1/5, -3/10, 2/5};
pn = {9/20, -2/5, 1/5, 1/2};
q = pn - p;
b[l_] := gam {1/l, 1, 1, 1};
s[k_, l_] := Inverse[m IdentityMatrix[4] + I Total[k b[l]]];
g[k_] := (s[k, 1] + s[k, 2])/2;
v = Table[Sum[s[pn, l].(I b[l][[j]]).s[p, l]/2, {l, 1, 2}], {j, 1, 4}];
If[Total[q v] =!= g[p] - g[pn], Exit[1]];
t = UnitVector[4, 1] - q[[1]] q/(q.q);
full = Inverse[g[pn]].Total[t v].Inverse[g[p]];
coef = FullSimplify[-I Tr[gam[[1]].full]/4];
bare = 3 t[[1]]/4;
Print["Transverse time coefficient: ", N[coef, 16]];
Print["Mean bare coefficient: ", N[bare, 16]];
Print["Dressed minus bare: ", N[coef - bare, 16]];
