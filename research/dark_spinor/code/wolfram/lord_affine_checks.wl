(* From dark_spinor under research, run in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/lord_affine_checks.wl
   Compare stdout with results/lord_affine_checks_wolfram.txt. *)
(* Exact witnesses for Lord (4-43) through (4-46).
   First lower connection index is the field slot. *)
check[id_, yes_, note_] := If[TrueQ[yes], Print[id <> " " <> note <> ": PASS"],
  Print[id <> " " <> note <> ": FAIL"]; Exit[1]];
allZero[values_] := And @@ ((Expand[#] === 0 &) /@ Flatten[values]);
coords = {t, x, y, z};
metric = DiagonalMatrix[{1, -(1 + t^2), -1, -1}];
levi[a_, b_, c_] := (D[metric[[a, c]], coords[[b]]] +
    D[metric[[b, c]], coords[[a]]] - D[metric[[a, b]], coords[[c]]])/2;
(* Add a simple antisymmetric connection difference to the Levi-Civita
   term to test a metric-compatible connection with torsion. *)
lowered[a_, b_, c_] := levi[a, b, c] + (a - c) (a + c + b t);
torsion[a_, b_, c_] := lowered[a, b, c] - lowered[b, a, c];
check["L-D29",
  allZero[Table[D[metric[[a, c]], coords[[b]]] - lowered[a, b, c] - lowered[c, b, a],
    {a, 4}, {b, 4}, {c, 4}]] &&
  allZero[Table[(lowered[a, b, c] + lowered[b, a, c])/2 - levi[a, b, c] -
    (torsion[b, c, a] + torsion[a, c, b])/2, {a, 4}, {b, 4}, {c, 4}]] &&
  torsion[1, 2, 1] === -3 - t, "compatible affine split and Lord torsion under (4-43)-(4-44)"];

(* A separate polynomial connection and covector. Differentiate the first
   derivative as a two-covector and compare to curvature plus torsion. *)
gam[a_, b_, c_] := (a - b) (c + 1) + t (a c - b) + x (a - b c);
cov = {1 + t x, 2 + y + t^2, 3 + x z, 4 + y x};
first = Table[D[cov[[a]], coords[[b]]] - Sum[gam[a, b, k] cov[[k]], {k, 4}],
  {a, 4}, {b, 4}];
second[a_, b_, c_] := D[first[[a, b]], coords[[c]]] -
  Sum[gam[a, c, k] first[[k, b]] + gam[b, c, k] first[[a, k]], {k, 4}];
curv[mu_, nu_, rho_, sigma_] := D[gam[rho, mu, sigma], coords[[nu]]] -
  D[gam[rho, nu, sigma], coords[[mu]]] +
  Sum[gam[rho, mu, k] gam[k, nu, sigma] - gam[rho, nu, k] gam[k, mu, sigma], {k, 4}];
curvePart[mu_, nu_, rho_] := Sum[curv[mu, nu, rho, k] cov[[k]], {k, 4}];
torsionPart[mu_, nu_, rho_] :=
  Sum[(gam[mu, nu, k] - gam[nu, mu, k]) first[[rho, k]], {k, 4}];
check["L-D30",
  allZero[Table[second[rho, nu, mu] - second[rho, mu, nu] -
    curvePart[mu, nu, rho] - torsionPart[mu, nu, rho], {mu, 4}, {nu, 4}, {rho, 4}]] &&
  Expand[curvePart[1, 2, 1]] =!= 0 && Expand[torsionPart[1, 2, 1]] =!= 0,
  "rank-two differentiation recovers (4-45)-(4-46) with nonzero curvature and torsion"];
