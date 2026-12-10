(* Check the weak-coupling frame formulas with a nondiagonal frame. *)
check[id_, yes_, note_] := If[TrueQ[yes], Print[id <> " " <> note <> ": PASS"],
  Print[id <> " " <> note <> ": FAIL"]; Exit[1]];
zero[q_] := And @@ ((Cancel[Together[#]] === 0 &) /@ Flatten[q]);
eta = DiagonalMatrix[{1,-1,-1,-1}];
b = {{1+t,x,0,0},{0,2+x,t,0},{0,0,-1,y},{0,0,0,3}};
h = IdentityMatrix[4] + g b;
e = Inverse[h];
metric = e.eta.Transpose[e];
project = e.b;
lowered = project.metric;
slope = -(lowered+Transpose[lowered]);
check["L-D33", zero[D[h,g]-b] && !zero[D[h,g]-b/2] &&
  zero[D[metric,g]-slope] && !zero[D[metric,g]-slope/2] &&
  zero[(D[metric,g] /. g->0) + b.eta + eta.Transpose[b]],
  "fixed frame profile yields full variation and full metric slope"];

(* Enforce the frame conversion equation componentwise with constant
   Clifford matrices and a nonzero antisymmetric auxiliary Lorentz pair. *)
hTest = h /. {t->1,x->2,y->-1};
eTest = Inverse[hTest];
coord = {t,x,y,z};
derivative = Table[D[h[[f,r]],coord[[m]]] /. {t->1,x->2,y->-1},
  {f,4},{m,4},{r,4}];
aux = Table[(a+f+j) (f-j) eta[[j,j]],{a,4},{f,4},{j,4}];
converted = Table[Total[Flatten[Table[
  eTest[[m,a]] aux[[a,f,j]] hTest[[j,r]],{a,4},{j,4}]]],
  {f,4},{m,4},{r,4}];
affineMixed = 2 g converted - derivative;
check["L-D34", zero[derivative - 2 g converted + affineMixed] &&
  !zero[derivative - 2 g converted + (g converted - derivative/2)] &&
  zero[affineMixed /. g->0],
  "constant gamma gives twice the auxiliary term and the full frame derivative"];
