(* DS-B88. Derive the positive frequency angular response, then
   check the subtracted forward logarithm with high-precision quadrature. *)
mass=3; kf=2; g2=4/25; multiplicity=4;
pref=g2 multiplicity/Pi^2;
plasma=pref kf^3/(3 mass);
recoil[q_] := q^2/(2 mass);
width[p_,q_] := p q/mass;
angular[p_,q_,v_] := Log[(v^2+(recoil[q]+width[p,q])^2)/
  (v^2+(recoil[q]-width[p,q])^2)]/(2 width[p,q]);
(* This checks the two terms used to derive the exact leading coefficient
   and bounded remainder in the small squared-transfer limit. *)
local=Assuming[p>0&&v>0,FullSimplify[Series[angular[p,q,v],{q,0,4}]]];
If[FullSimplify[{SeriesCoefficient[local,{q,0,2}],SeriesCoefficient[local,{q,0,4}]}-
 {1/(mass v^2),-p^2/(mass^3 v^4)},p>0&&v>0]=!={0,0},Exit[1]];
ratio[q_?NumericQ,v_?NumericQ] := pref/q^2 NIntegrate[
 p^2 angular[p,q,v],{p,0,kf},WorkingPrecision->35,
 AccuracyGoal->23,PrecisionGoal->23];
static[q_] := With[{x=q/(2 kf)},pref mass kf
 (1/2+(1-x^2) Log[(1+x)/(1-x)]/(4 x))];
csv[row_] := Print[StringRiffle[ToString[InputForm[N[#]]]&/@row,","]];
Print["DS-B88 symbolic q^2 and q^4 coefficients verified"];
Print["q,nu,chi,scaled_propagator,scaled_forward_limit"];
Do[If[v==0,chi=static[q];csv[{q,v,chi,q^2/(q^2+chi),0}],
 r=ratio[q,v];csv[{q,v,q^2 r,1/(1+r),1/(1+plasma/v^2)}]],
 {q,{1/1000,3/1000,1/100,3/100,1/10,3/10,4/5}},{v,{0,1/5,3/5}}];
(* Integrate in q after subtracting the forward pole in q^2. The
   difference of the propagator coefficients is O(q^2), hence the radial
   q integrand has a regular zero endpoint even when k=p. *)
residue[q_?NumericQ,v_?NumericQ] := If[q==0,0,
 2 (1/(1+ratio[q,v])-1/(1+plasma/v^2))/q];
Print["p_minus_k,nu,angular_kernel,logarithm,remainder"];
Do[
 v=1/5; p2=kf+diff;
 remainder=g2/(4 kf p2) NIntegrate[residue[q,v],{q,diff,kf+p2},
   WorkingPrecision->25,AccuracyGoal->13,PrecisionGoal->13];
 If[diff==0,Print["0.0,0.2,,,"<>ToString[InputForm[N[remainder]]]],
  logarithm=g2/(4 kf p2 (1+plasma/v^2)) 2 Log[(kf+p2)/diff];
  csv[{diff,v,logarithm+remainder,logarithm,remainder}]],
 {diff,{1/10,1/100,1/1000,1/10000,0}}];
Exit[0];
