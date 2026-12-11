(* From dark_spinor under research, run in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/spinor_stress_checks.wl
   Compare stdout with results/spinor_stress_checks_wolfram.txt. *)
(* Verify the term varying the torsion-free spin connection in the
   Hermitian kinetic density using independent symbolic coefficients. *)
one = IdentityMatrix[2]; zero = ConstantArray[0,{2,2}];
pauli = {{{0,1},{1,0}},{{0,-I},{I,0}},{{1,0},{0,-1}}};
gamma = Prepend[(ArrayFlatten[{{zero,#},{-#,zero}}] & /@ pauli),
  ArrayFlatten[{{zero,one},{one,zero}}]];
biv[a_,b_] := (gamma[[a]].gamma[[b]]-gamma[[b]].gamma[[a]])/2;
ds[k_,a_,b_] := sGrad[k,Min[a,b],Max[a,b]];
(* Treat sGrad as the derivative of a symmetric coframe variation.
   Contract the corresponding torsion-free connection variation with the
   Clifford bivector. *)
insertion = Sum[(ds[b,a,c]-ds[a,b,c])*
  (gamma[[c]].biv[a,b]+biv[a,b].gamma[[c]]),{c,4},{a,4},{b,4}];
If[Map[Expand,insertion,{2}] =!= ConstantArray[0,{4,4}],
  Print["L-D27 FAIL"]; Exit[1]];
Print["L-D27 symmetric coframe variation cancels the spin-connection insertion: PASS"];

(* Check the conversion of the scalar kinetic and volume variation
   coefficients into the Hilbert convention T=2 delta S/delta g^mu nu. *)
dInverse[mu_,nu_] := deltaMetric[Min[mu,nu],Max[mu,nu]];
v = Array[grad,{4}]; vBar = Array[gradBar,{4}];
kineticScalarVariation = Sum[dInverse[mu,nu] vBar[[mu]] v[[nu]],{mu,4},{nu,4}];
metric = DiagonalMatrix[{1,-1,-1,-1}];
volumeTerm = -(1/2) ell Sum[metric[[mu,nu]] dInverse[mu,nu],{mu,4},{nu,4}];
t = Outer[Times,vBar,v]+Outer[Times,v,vBar]-ell metric;
check = Expand[kineticScalarVariation+volumeTerm -
    Sum[dInverse[mu,nu] t[[mu,nu]]/2,{mu,4},{nu,4}]];
If[check =!= 0, Print["L-D28 FAIL"]; Exit[1]];
Print["L-D28 complex canonical scalar Hilbert tensor variation: PASS"];
