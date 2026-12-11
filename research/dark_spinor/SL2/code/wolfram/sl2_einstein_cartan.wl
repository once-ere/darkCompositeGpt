(* DS-G97e: arbitrary antisymmetric contorsion, exact elimination. *)
(* Contorsion is the difference of the independent spin connection and the
   torsion-free one. The first index is the derivative slot; the last two
   lower frame indices are antisymmetric. *)
metric={1,-1,-1,-1};
slots=Select[Tuples[Range[4],3],#[[2]]<#[[3]]&];
coords=Array[k,Length[slots]];
lookup=AssociationThread[slots->coords];
low[a_,b_,c_] := Which[b<c,lookup[{a,b,c}],b>c,-lookup[{a,c,b}],True,0];
(* The four contravariant axial-current components form j. The metric lowers
   the current in the alternating-symbol contraction. The adopted curvature
   sign places a minus sign in front of curv. *)
j=Array[j5,4];
curv=Sum[metric[[a]] metric[[b]] metric[[c]]
  (low[a,a,c] low[b,c,b]-low[b,a,c] low[a,c,b]),{a,4},{b,4},{c,4}];
source=-Sum[Signature[{a,b,c,d}] low[a,b,c] metric[[d]] j[[d]]/4,{a,4},{b,4},{c,4},{d,4}];
action=Expand[-curv/(2 kap)+source];
(* Differentiate with respect to the independent components, then test the
   exact proposed stationary solution. The Hessian determinant tests its
   uniqueness for positive gravitational coupling kap. *)
gradient=D[action,{coords}];
hessian=D[gradient,{coords}];
det=FullSimplify[Det[hessian],kap>0];
candidate=Table[-kap Sum[Signature[Append[slot,d]] j[[d]],{d,4}]/4,{slot,slots}];
rules=Thread[coords->candidate];
stationary=Expand[gradient/.rules];
contact=Expand[action/.rules];
norm=j.DiagonalMatrix[metric].j;
If[det=!=256/kap^24 || stationary=!=ConstantArray[0,24] ||
 Expand[contact-3 kap norm/16]=!=0,Exit[1]];
(* DS-G97g: normalized auxiliary integral and its continuum source dependence. *)
If[Environment["DARK_SL2_CONTORSION_GAUSSIAN"]==="1",
   h=hessian/.kap->1;
   eigen=Sort[Eigenvalues[h]];
   If[Tally[eigen]=!={{-2,4},{-1,8},{1,8},{2,4}},Exit[2]];
   jcoef=gradient/.Thread[coords->0]/.kap->1;
   checked=FullSimplify[-jcoef.Inverse[h].jcoef/2-3 norm/16];
   If[checked=!=0,Exit[3]];
   (* Pair opposite eigenvalues before multiplying the complex Gaussian
      factors. Positive damping selects the square-root branch by
      continuation from positive real precision. *)
   gaussVac=(2 Pi)^12/Product[4 eps^2+(cell/kap)^2 lam^2,
     {lam,{1,1,1,1,2,2}}];
   vacuumResidual=FullSimplify[
      (gaussVac/.eps->0)-(2 Pi)^12 kap^12/(16 cell^12),{kap>0,cell>0}];
   If[vacuumResidual=!=0,Exit[4]];
   (* On the unit box let cell density and timelike current each be 1+x. The
      other three directions have constant integrand and supply l^3 cells per
      layer. *)
   continuous=Integrate[3 (1+x)^3/16,{x,0,1}];
   rows=Table[Module[{a=1/l,u,logValue},
       u=jcoef/.Thread[j->{1,0,0,0}];
       logValue=-(l^3 a^4 Sum[(1+(i+1/2)a)^3,{i,0,l-1}])*
        u.Inverse[2 a^2 IdentityMatrix[24]-I h].u/2;
       {l,N[Re[logValue],14],N[Im[logValue],14]}],
       {l,{4,8,16,32,64}}];
   Print["DS-G97g spectrum=",Tally[eigen]," source_residual=",checked,
      " vacuum_residual=",vacuumResidual," continuum_phase=",continuous,
      " damped_source_values=",rows];
   Exit[0];
];
Print["DS-G97e Hessian_determinant=",det," stationary_max=",
 Max[Abs[stationary]]," contact=",contact];
Exit[0];
