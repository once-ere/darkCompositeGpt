(* From dark_spinor under research, run in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/gravity_sources.wl
   Compare stdout with results/gravity_sources_wolfram.txt. *)
(* Einstein tensors and scalar-source consistency with +--- signature
   and R^rho_{sigma mu nu} from the vector curvature commutator. *)
check[id_, result_, note_] := If[TrueQ[result],
  Print[id <> " " <> note <> ": PASS"],
  Print[id <> " " <> note <> ": FAIL"]; Exit[1]];

(* Contract the Levi-Civita connection to Ricci curvature and subtract
   half the scalar curvature times the metric. The signs follow the
   supplied metric. *)
einstein[coords_List, met_List, assumptions_] := Module[{connection, ricci, scalar},
  connection = Table[Simplify[
     (KroneckerDelta[row,v] D[met[[row]],coords[[u]]] +
      KroneckerDelta[row,u] D[met[[row]],coords[[v]]] -
      KroneckerDelta[u,v] D[met[[u]],coords[[row]]])/(2 met[[row]])],
    {row,4},{u,4},{v,4}];
  ricci = Table[Sum[D[connection[[row,v,s]],coords[[row]]] -
    D[connection[[row,row,s]],coords[[v]]] +
    Sum[connection[[row,row,l]] connection[[l,v,s]] -
        connection[[row,v,l]] connection[[l,row,s]],{l,4}],{row,4}],{s,4},{v,4}];
  scalar = Sum[ricci[[row,row]]/met[[row]],{row,4}];
  FullSimplify[ricci - DiagonalMatrix[met] scalar/2, assumptions]
];
zero4 = ConstantArray[0,{4,4}];
flrwExpected = DiagonalMatrix[Join[{3 (a'[t]/a[t])^2},
    ConstantArray[-(2 a[t] a''[t]+a'[t]^2),3]]];
check["L-D24", FullSimplify[einstein[{t,x,y,z},{1,-a[t]^2,-a[t]^2,-a[t]^2},a[t]>0]
  - flrwExpected,a[t]>0] === zero4, "flat FLRW Einstein tensor"];
f = 1-2 M/r;
check["L-D25", einstein[{t,r,theta,phi},{f,-1/f,-r^2,-r^2 Sin[theta]^2},
    M>0 && r>2 M && 0<theta<Pi] === zero4, "Schwarzschild exterior vacuum Einstein tensor"];

(* A general real potential V(Re delta, Im delta) with complex canonical kinetic
   term, after restricting to a homogeneous field on flat FLRW. *)
rho = q'[t]^2 + w'[t]^2 + V[q[t],w[t]];
p = q'[t]^2 + w'[t]^2 - V[q[t],w[t]];
eomQ = q''[t] + 3 H q'[t] + Derivative[1,0][V][q[t],w[t]]/2;
eomW = w''[t] + 3 H w'[t] + Derivative[0,1][V][q[t],w[t]]/2;
check["L-D26", Expand[D[rho,t]+3 H (rho+p)-2 q'[t] eomQ-2 w'[t] eomW] === 0,
   "canonical complex condensate energy conservation equals both field equations"];
