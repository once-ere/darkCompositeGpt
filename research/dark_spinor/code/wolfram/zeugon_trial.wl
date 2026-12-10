(* Variational trial energy for the attractive eigenvalue of massive exchange. *)
check[id_, condition_, explanation_] := If[TrueQ[condition],
  Print[id <> " " <> explanation <> ": PASS"], Print[id <> ": FAIL"]; Exit[1]];
moment[n_, rate_] := n!/rate^(n+1);
radialCheck[l_] := Module[{q, norm, gradient, energy, threshold, tStar},
  q = 2 l + 2;
  norm = moment[q,t];
  (* Radial derivative contribution and l(l+1)/r^2 angular term. *)
  gradient = (t/2)^2 norm - l t moment[q-1,t] + l (2 l+1) moment[q-2,t];
  energy = Together[4 gradient/norm - 8 kappa moment[q-1,1+t]/norm];
  threshold = q (1+t)^q/(8 t^(q-1));
  tStar = q-1;
  (* The derivative has the sign of t-(q-1) on the positive axis. *)
  If[Together[gradient/norm-t^2/4] =!= 0 ||
    Together[D[threshold,t] - q (1+t)^(q-1) (t-tStar)/(8 t^q)] =!= 0, Exit[1]];
  {threshold /. t -> tStar, (energy /. t -> tStar)}
];
check["DS-B02", (radialCheck[0] /. kappa -> 11/10) === {1,-1/10},
  "l=0 sufficient threshold=1; scaled trial energy=-1/10"];
check["DS-B03", (radialCheck[1] /. kappa -> 5) === {128/27,-63/128},
  "l=1 sufficient threshold=128/27; scaled trial energy=-63/128"];
