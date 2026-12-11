(* From dark_spinor under research, run in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/dirac_backgrounds.wl
   Compare stdout with results/dirac_backgrounds_wolfram.txt. *)
(* Derive the torsion-free spin connection from diagonal coframes and
   contract it with gamma^mu on FLRW and exterior Schwarzschild. *)
check[id_, condition_, note_] := If[TrueQ[condition],
  Print[id <> " " <> note <> ": PASS"],
  Print[id <> " " <> note <> ": FAIL"]; Exit[1]];
one = IdentityMatrix[2]; zero = ConstantArray[0,{2,2}];
pauli = {{{0,1},{1,0}},{{0,-I},{I,0}},{{1,0},{0,-1}}};
gamma = Prepend[(ArrayFlatten[{{zero,#},{-#,zero}}] & /@ pauli),
  ArrayFlatten[{{zero,one},{one,zero}}]];
eta = {1,-1,-1,-1};
comm[a_, b_] := a.b-b.a;

(* For a diagonal coframe, reconstruct the torsion-free connection from
   the exterior derivatives, then contract its spin lift with the Dirac
   matrices. *)
geometry[coords_List, h_List, assumptions_] := Module[
  {met, christoffel, omega, spin, contract, metricCheck},
  met = eta h^2;
  christoffel[r_, u_, v_] :=
    (KroneckerDelta[r,v] D[met[[r]],coords[[u]]] +
      KroneckerDelta[r,u] D[met[[r]],coords[[v]]] -
      KroneckerDelta[u,v] D[met[[u]],coords[[r]]])/(2 met[[r]]);
  (* omega_{mu a b}=eta_aa h_a (partial_mu e_b^a + Gamma^a_{mu b} e_b^b). *)
  omega[mu_, a_, b_] := eta[[a]] h[[a]] (KroneckerDelta[a,b] D[1/h[[b]],coords[[mu]]] +
    christoffel[a,mu,b]/h[[b]]);
  metricCheck = FullSimplify[Table[omega[mu,a,b]+omega[mu,b,a],
      {mu,4},{a,4},{b,4}], assumptions] === ConstantArray[0,{4,4,4}];
  spin[mu_] := Total[Flatten[Table[omega[mu,a,b] comm[gamma[[a]],gamma[[b]]]/8,
    {a,4},{b,4}],1]];
  contract = Total[Table[gamma[[mu]].spin[mu]/h[[mu]],{mu,4}]];
  {metricCheck, FullSimplify[contract, assumptions]}
];

bgFLRW = geometry[{t,x,y,z},{1,scale[t],scale[t],scale[t]},scale[t]>0];
expectedFLRW = 3 scale'[t] gamma[[1]]/(2 scale[t]);
check["L-D20", bgFLRW[[1]] && Simplify[bgFLRW[[2]]-expectedFLRW] === ConstantArray[0,{4,4}],
  "FLRW spin term is 3 H gamma^0/2"];

f = 1-2 mass/r;
bgStatic = geometry[{t,r,theta,phi},{Sqrt[f],1/Sqrt[f],r,r Sin[theta]},
  mass>0 && r>2 mass && 0<theta<Pi];
expectedStatic = Sqrt[f] (1/r+D[f,r]/(4 f)) gamma[[2]] + Cot[theta] gamma[[3]]/(2 r);
check["L-D21", bgStatic[[1]] &&
  FullSimplify[bgStatic[[2]]-expectedStatic,mass>0 && r>2 mass && 0<theta<Pi] === ConstantArray[0,{4,4}],
  "Schwarzschild spin terms agree with the radial and polar weights"];
