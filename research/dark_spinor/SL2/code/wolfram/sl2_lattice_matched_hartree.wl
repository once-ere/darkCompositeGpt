(* Check the zero-heat lattice and heat-dominated continuum endpoints
   with independent one-dimensional quadrature. *)
weights = {69.39929248, 103.65838704};
gamma = 1/1000;
slopes = 3/weights;
k = 4/Pi^2;
ratio = gamma Max[weights]^2 (1/k - Log[1 + 1/k])/(9 Pi^2 k^2);
If[ratio >= 1, Exit[1]];
Print["Joint uniform contraction bound: ", N[ratio, 13]];
(* Schwinger parameterization of the inverse lattice Laplacian.
   An angular average of exp[-2t (1-Cos[p])] is Exp[-2t] BesselI[0,2t].
   The fourth power accounts for four independent coordinates. *)
lattice = NIntegrate[(Exp[-2 t] BesselI[0, 2 t])^4,
 {t, 0, 1, 10, Infinity}, AccuracyGoal -> 10, WorkingPrecision -> 20];
Print["ell=1 a=0: w=", lattice/slopes];
(* After spatial heat scaling and the continuum temporal integral, use
   fixed-point iteration with an accuracy test in the two variances. *)
radial[d_, b_] := NIntegrate[r^2 Exp[-2 r^2]/
  (4 Pi^2 Sqrt[d] Sqrt[d r^2 + gamma b (Exp[-2 r^2] - 1 + 2 r^2)]),
  {r, 0, 1, 4, Infinity}, AccuracyGoal -> 10];
map[w_] := MapThread[radial, {slopes, 12 w + 4 Reverse[w]}];
sol = FixedPoint[map, {0., 0.}, 40, SameTest -> (Max[Abs[#1 - #2]] < 10^-12 &)];
If[Max[Abs[map[sol] - sol]] > 10^-10, Exit[1]];
Print["ell=0 a=1: w=", sol];
