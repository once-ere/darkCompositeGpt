(* Independent full-domain slope integral. The spectral densities are
   the reference amplitude and transverse vector measures. *)
(* Diagonalize the orthonormal Legendre recurrence matrix. The first
   components of its normalized eigenvectors give Gauss weights. *)
rule[n_, a_, b_] := Module[{off, matrix, eig, vec},
  off = N[Table[j/Sqrt[4 j^2 - 1], {j, n - 1}]];
  matrix = DiagonalMatrix[off, 1] + DiagonalMatrix[off, -1];
  {eig, vec} = Eigensystem[matrix];
  Transpose[{(a + b + (b - a) eig)/2, (b - a) vec[[All, 1]]^2}]];
(* Spectral measure in the logarithmic mass coordinate ell, with
   ell=(u/(1-u))^2 as in the reference. The vector starts with a
   massless atom and the amplitude spectral measure has no atom. *)
spectral[n_] := Prepend[Cases[rule[n, 0., 1.], {u_, w_} :>
    Module[{ell, beta, l, t, re0, rev, rea, ima, imv, jac},
      ell = (u/(1 - u))^2;
      If[ell > 700., Nothing,
      beta = Sqrt[1 - Exp[-ell]];
      l = ell + 2 Log[1 + beta];
      t = beta - beta^3/3;
      re0 = (-2 + beta l)/(8 Pi^2);
      rev = .01 - (-16/9 + 2 beta^2/3 + t l)/(8 Pi^2);
      rea = .02 - .05 Exp[-ell] - beta^2 re0;
      ima = beta^3/(8 Pi);
      imv = t/(8 Pi);
      jac = 2 u/(1 - u)^3;
      {Exp[ell], w jac ima/(Pi (rea^2 + ima^2)), w jac imv/(Pi (rev^2 + imv^2))}]]],
    {0., 0., 100.}];
(* u compactifies the radius on the positive half-line. The soft
   coefficient is evaluated by its Feynman-parameter integral, using
   a hyperbolic map to resolve both endpoints at large radius. *)
parameter[k_?NumericQ, nodes_] := Module[{extent, scale, edge, wx},
  scale = .25/(.25 + k^2);
  extent = ArcSinh[Sqrt[.5/scale]];
  edge = scale Sinh[extent nodes[[All, 1]]]^2;
  wx = nodes[[All, 2]] scale extent Sinh[2 extent nodes[[All, 1]]];
  Total[2 wx (1 - 2 edge (1 - edge))/(.25 + edge (1 - edge) k^2)]/(8 Pi^2)];
slope[n_] := Module[{spec, nodes, integrand, masses, amps, vectors},
  spec = spectral[3 n]; nodes = rule[48, 0., 1.];
  {masses, amps, vectors} = Transpose[spec];
  integrand[u_?NumericQ] := Module[{k, weights, c},
    If[u <= 0. || u >= 1., Return[0.]];
    k = u/(1 - u); weights = 1./(k^2 + masses);
    c = parameter[k, nodes];
    -k^5 (amps.weights) (vectors.weights) c^2/(16 Pi^2 (1 - u)^2)];
  NIntegrate[integrand[u], {u, 0., .25, .5, .75, .9, .99, 1.},
    Method -> {"GlobalAdaptive", "SymbolicProcessing" -> 0},
    AccuracyGoal -> 10, PrecisionGoal -> 8]];
Do[With[{answer = slope[n]}, Print["order=", n, " slope=", InputForm[answer]];
    If[!NumberQ[answer] || Abs[answer + 0.0248324797] > 1*^-7, Exit[1]]],
  {n, {40, 64, 96}}];
