(* From research/dark_spinor, run in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/residual_anomalies.wl
   Compare stdout with results/residual_anomalies_wolfram.txt. *)
(* Trace the adjoint generators to obtain the quadratic index and the
   symmetrized cubic tensor. The doubled quadratic index gives the parity
   check used for the SU(2) global anomaly. *)
adj = Table[-I Signature[{a,b,c}], {a,3}, {b,3}, {c,3}];
traces = Table[Tr[adj[[a]].adj[[b]]], {a,3}, {b,3}];
cubic = Table[Tr[adj[[a]].(adj[[b]].adj[[c]] + adj[[c]].adj[[b]])], {a,3},{b,3},{c,3}];
If[traces =!= 2 IdentityMatrix[3] || cubic =!= ConstantArray[0,{3,3,3}], Exit[1]];
If[OddQ[2 traces[[1,1]]], Exit[1]];
Print["DS-G45 adjoint Dynkin index ", traces[[1,1]], "; cubic tensor all zero; doubled index ", 2 traces[[1,1]]];
(* Rewrite the right-handed part of a Dirac adjoint as left-handed fields of
   opposite charge. Sum the resulting charges and their cubes for the
   residual Abelian anomalies. *)
weights = Sort[Eigenvalues[adj[[3]]]];
leftWeylWeights = Join[weights, -weights];
linear = Total[leftWeylWeights];
abelianCubic = Total[leftWeylWeights^3];
If[weights =!= {-1,0,1} || linear != 0 || abelianCubic != 0, Exit[1]];
Print["DS-G46 left-Weyl charges ", leftWeylWeights, "; linear ", linear, "; cubic ", abelianCubic];
(* Multiply the formal curvature expansions and extract the degree-six index
   coefficient. The auxiliary variable t keeps track of the form degree. *)
chern = Expand[Total[1 + # t f + (# t f)^2/2 + (# t f)^3/6 & /@ leftWeylWeights]];
index = Coefficient[Expand[(1 - t^2 p1/24) chern],t,3];
If[index =!= 0, Exit[1]];
Print["DS-G46 degree-six index coefficient ", index];
