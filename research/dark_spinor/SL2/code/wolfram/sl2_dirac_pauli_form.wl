(* DS-B99l. Project the one-loop gamma numerator between on-shell
   spin projectors at an exact Breit-frame momentum. *)
sigma=Table[PauliMatrix[j],{j,3}];z2=ConstantArray[0,{2,2}];
eta={1,-1,-1,-1}; id=IdentityMatrix[4];
g=Join[{DiagonalMatrix[{1,1,-1,-1}]},
   Table[ArrayFlatten[{{z2,sigma[[j]]},{-sigma[[j]],z2}}],{j,3}]];
slash[p_]:=Sum[eta[[j]]p[[j]]g[[j]],{j,4}];
p={5/4,-3/4,0,0}; pp={5/4,3/4,0,0};
left=slash[pp]+id; right=slash[p]+id;
numerator[mu_,x_,y_]:=Module[{a=(1-x)pp-y p,b=(1-y)p-x pp},
 Sum[eta[[j]] g[[j]].(slash[a]+id).g[[mu]].(slash[b]+id).g[[j]],{j,4}]];
asym[mu_]:=left.(numerator[mu,x,y]+numerator[mu,y,x]).right/2;
projected[mu_]:=left.g[[mu]].right;
(* The third component has zero (p+p') coefficient. Determine the
   gamma coefficient there and verify all four matrix components. *)
cg=FullSimplify[Tr[Transpose[Conjugate[projected[3]]].asym[3]]/
  Tr[Transpose[Conjugate[projected[3]]].projected[3]]];
cp=2 (x+y)(1-x-y);
Do[If[!TrueQ[FullSimplify[asym[mu]-cg projected[mu]-
  cp (p[[mu]]+pp[[mu]]) left.right]==ConstantArray[0,{4,4}]],Exit[1]],{mu,4}];
Print["Pauli numerator after on-shell projection: ",cp];
(* Four-dimensional radial measure after angular integration. *)
radial=Integrate[ell^3/(ell^2+delta)^3,{ell,0,Infinity},
  Assumptions->delta>0]/(8 Pi^2);
If[!TrueQ[FullSimplify[radial==1/(32 Pi^2 delta),delta>0]],Exit[4]];
Print["Pauli radial integral: ",radial];

(* At zero photon mass the u integral is elementary. Check the
   resulting one-dimensional integral by adaptive quadrature. *)
closed[s_]:=If[s==0,1,4 ArcSinh[Sqrt[s]/2]/Sqrt[s(s+4)]];
Do[
 val=NIntegrate[1/(1+s x(1-x)),{x,0,1},WorkingPrecision->25,PrecisionGoal->15];
 If[Abs[val-closed[s]]>10^-12,Exit[2]];
 Print["Massless transfer and normalized form factor: ",{s,N[val,17]}],
 {s,{0,1,4,16,64}}];
massive=NIntegrate[2u^2(1-u)/(u^2(1+4x(1-x))+(1-u)/25),
   {u,0,1/4,1},{x,0,1},WorkingPrecision->20,PrecisionGoal->10,
   Method->{"GlobalAdaptive","SymbolicProcessing"->0}];
If[Abs[massive-0.423747376874]>10^-9,Exit[3]];
Print["At transfer 4 and photon mass 1/5: ",massive];
