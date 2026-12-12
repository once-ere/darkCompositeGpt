(* Independent radial multiplicity sum for the three spatial directions. *)
cut = 20;
counts = CoefficientList[Expand[(1 + 2 Sum[x^(k^2), {k, 1, cut}])^3], x];
(* Keep enough digits that summing the finite differences is stable. *)
q = N[2 Pi, 32];
c = {1, -3, 3, -1};
mass = N[Table[49/100 + 25 j/4, {j, 0, 3}], 32];
(* Cubic symmetry replaces k_1^2 by one third of the squared spatial radius. *)
entry[n_, r_, j_, comp_] := Module[{t, s, crossed, pair},
 t = q n;
 s = q^2 r;
 crossed = t (t + q) + s;
 pair = If[comp == 0, t (t + q), s/3];
 4 (mass[[j]] + crossed - 2 pair)/
 ((mass[[j]] + t^2 + s) (mass[[j]] + (t + q)^2 + s))
];
pol[comp_] := -Sum[counts[[r+1]] Total[Table[c[[j]] entry[n, r, j, comp], {j, 1, 4}]],
 {n, -cut, cut}, {r, 0, Length[counts] - 1}];
long = pol[0];
trans = pol[1];
Print["cut=20: longitudinal=", N[long, 14], ", transverse=", N[trans, 14]];
Print["Screened scalar at the benchmark: ", N[1/(1 + q^2 + trans/5), 14]];
If[Abs[long] >= 10^-6, Exit[1]];
