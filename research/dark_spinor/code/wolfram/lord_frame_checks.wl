(* An exact nonconstant frame for Lord (4-33)–(4-39).
   Indices in this code are 1-based; frame 1 is time and frame 2 is x. *)
check[id_, result_, note_] := If[TrueQ[result],
  Print[id <> " " <> note <> ": PASS"],
  Print[id <> " " <> note <> ": FAIL"]; Exit[1]];
eta = DiagonalMatrix[{1, -1, -1, -1}];
coords = {t, x, y, z};
h = DiagonalMatrix[{1, Exp[t], 1, 1}];
invH = Inverse[h];
zero4 = ConstantArray[0, 4];
d[a_Integer, fun_] := Sum[h[[a, mu]] D[fun, coords[[mu]]], {mu, 4}];
dCoordinate[mu_Integer, fun_] := Sum[invH[[mu, a]] d[a, fun], {a, 4}];
simplifyZero[expr_] := TrueQ[Simplify[expr] == 0];

metricUp = Transpose[h].eta.h;
metricDown = Inverse[metricUp];
check["L-D13", metricUp.metricDown === IdentityMatrix[4] &&
  h.metricDown.Transpose[h] === eta, "reference vectors and metric identities (4-33)-(4-36)"];

(* A teleparallel affine connection, using zero frame connection for this
   witness. Gamma^rho_{sigma a} = -h_sigma^b d_a h_b^rho. *)
affine[rho_Integer, sigma_Integer, a_Integer] :=
  -Sum[invH[[sigma, b]] d[a, h[[b, rho]]], {b, 4}];
residual[a_Integer, b_Integer, rho_Integer] :=
  d[a, h[[b, rho]]] + Sum[affine[rho, mu, a] h[[b, mu]], {mu, 4}];
allResiduals = Flatten[Table[residual[a, b, rho], {a, 4}, {b, 4}, {rho, 4}]];
printedWitness = d[1, h[[1, 2]]] + Sum[affine[2, mu, 1] h[[2, mu]], {mu, 4}];
check["L-D14", allResiduals === ConstantArray[0, 64] && printedWitness === -Exp[t],
  "frame derivative in (4-37) needs the differentiated row b"];

vFrame = {t^2+y, t+x^2, z+x, x t};
vCoord = Transpose[h].vFrame;
derivative[a_Integer, rho_Integer] := d[a, vCoord[[rho]]] +
  Sum[affine[rho, mu, a] vCoord[[mu]], {mu, 4}];
vectorResiduals = Flatten[Table[derivative[a, rho] -
  Sum[h[[b, rho]] d[a, vFrame[[b]]], {b, 4}], {a, 4}, {rho, 4}]];
check["L-D15", And @@ (simplifyZero /@ vectorResiduals),
  "corrected upper free index rho in (4-38) gives compatible vector differentiation"];

(* X_ab^c are the coefficients of the frame commutators. Their
   coordinate projection and the derivatives of the inverse frame cancel. *)
bracket = Table[Sum[(d[a, h[[b, nu]]] - d[b, h[[a, nu]]]) invH[[nu, c]], {nu, 4}],
  {a, 4}, {b, 4}, {c, 4}];
yTerm[mu_Integer, nu_Integer, rho_Integer] :=
  Sum[invH[[mu, a]] invH[[nu, b]] bracket[[a, b, c]] h[[c, rho]], {a, 4}, {b, 4}, {c, 4}] +
  Sum[(dCoordinate[mu, invH[[nu, a]]] - dCoordinate[nu, invH[[mu, a]]]) h[[a, rho]], {a, 4}];
check["L-D16", bracket[[1, 2, 2]] === 1 &&
  And @@ (simplifyZero /@ Flatten[Table[yTerm[mu, nu, rho], {mu, 4}, {nu, 4}, {rho, 4}]]),
  "nonvanishing frame commutator and vanishing coordinate one in (4-39)"];
