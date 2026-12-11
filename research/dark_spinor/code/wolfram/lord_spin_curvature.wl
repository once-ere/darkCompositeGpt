(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/lord_spin_curvature.wl
   Compare stdout with results/lord_spin_curvature_wolfram.txt. *)
(* Compare the coordinate affine and spin curvatures with a nonzero
   metric-compatible, torsionful connection and constant Dirac matrices. *)
check[id_, yes_, note_] := If[TrueQ[yes], Print[id <> " " <> note <> ": PASS"],
  Print[id <> " " <> note <> ": FAIL"]; Exit[1]];
zero[expr_] := And @@ ((Expand[#] === 0 &) /@ Flatten[expr]);
comm[a_, b_] := a.b-b.a;
i2 = IdentityMatrix[2]; z2 = 0 i2;
pauli = {{{0,1},{1,0}},{{0,-I},{I,0}},{{1,0},{0,-1}}};
gamma = Prepend[(ArrayFlatten[{{z2,#},{-#,z2}}] & /@ pauli),
  ArrayFlatten[{{z2,i2},{i2,z2}}]];
sgn = {1,-1,-1,-1};
gamLow = Table[sgn[[a]] gamma[[a]], {a,4}];
biv = Table[comm[gamma[[a]],gamma[[b]]]/2, {a,4},{b,4}];
coords = {t,x,y,z};
(* Use an affine connection with nonzero derivatives and metric
   antisymmetry. Lift it to spin matrices using the Clifford bivectors. *)
aff = Table[(a-b) (a+b+m + (a+b) t - m x),
  {a,4},{m,4},{b,4}];
up[a_,m_,b_] := aff[[a,m,b]] sgn[[b]];
spin = Table[Total[Flatten[Table[aff[[a,m,b]] biv[[a,b]]/4,
  {a,4},{b,4}],1]],{m,4}];
covariantGamma = Table[comm[spin[[m]],gamLow[[a]]] +
  Total[Table[up[a,m,k] gamLow[[k]],{k,4}]],{m,4},{a,4}];
(* Calculate the affine curvature from derivatives and the quadratic
   connection terms. Independently calculate the spin curvature, then
   compare the lift. *)
curvature[mu_,nu_,a_,b_] := D[aff[[a,mu,b]],coords[[nu]]] -
  D[aff[[a,nu,b]],coords[[mu]]] + Total[Table[
    up[a,mu,k] aff[[k,nu,b]]-up[a,nu,k] aff[[k,mu,b]],{k,4}]];
lifted = Table[Total[Flatten[Table[curvature[mu,nu,a,b] biv[[a,b]]/4,
  {a,4},{b,4}],1]],{mu,4},{nu,4}];
spinField = Table[D[spin[[mu]],coords[[nu]]] - D[spin[[nu]],coords[[mu]]] +
  comm[spin[[mu]],spin[[nu]]],{mu,4},{nu,4}];
check["L-D31", zero[covariantGamma] && zero[spinField-lifted] &&
  !zero[spinField-2 lifted], "compatible spin curvature has quarter ordered sum; printed half doubles it"];

psi = {1+t x,2+y+t^2,3+x z,4+x y};
first = Table[D[psi,coords[[mu]]] - spin[[mu]].psi,{mu,4}];
second[mu_,nu_] := D[first[[nu]],coords[[mu]]] - spin[[mu]].first[[nu]] -
  Total[Table[up[nu,mu,k] first[[k]],{k,4}]];
(* In the second covariant derivative, the derivative slot is itself a
   covector index. The antisymmetrized result therefore contains the
   torsion contraction with the first derivative. *)
torsionTerm[mu_,nu_] := Total[Table[(up[mu,nu,k]-up[nu,mu,k]) first[[k]],{k,4}]];
check["L-D32", zero[Table[second[mu,nu]-second[nu,mu] -
  lifted[[mu,nu]].psi-torsionTerm[mu,nu],{mu,4},{nu,4}]] &&
  !zero[torsionTerm[1,2]], "rank-one spinor commutator includes the same Lord torsion term"];
