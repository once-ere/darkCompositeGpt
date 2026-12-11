(* DS-G97q. Check the second radial moment under the limiting gamma
   density and the smooth conformal example's continuum coefficient. *)
If[Integrate[y^3 Exp[-y],{y,0,Infinity}]=!=6,Exit[1]];
gradient=Integrate[(2 Pi amp Cos[2 Pi x])^2,{x,0,1}];
If[FullSimplify[gradient-2 Pi^2 amp^2]=!=0,Exit[2]];
(* Use the exact normalized Bessel difference independently of the Rust
   angular-deficit quadrature. The even anchors in the other directions
   occur with multiplicity (n-1)^3. *)
besselDensity[e_,g_] := If[g==0,1,
 e (BesselK[0,e]-BesselK[0,Sqrt[e^2+4 g^2]])/(2 g^2 BesselK[1,e])];
finite[amplitude_?NumericQ,n_,ratio_] := Module[{h=1/(2 n),e,coefficients},
 If[amplitude==0,Return[0]];
 e=ratio h;
 coefficients=Table[h^2 amplitude/2
   (Sin[2 Pi i/n]-Sin[2 Pi (i/n-h)]),{i,1,n-1}];
 -(n-1)^3 Total[Log[besselDensity[e,#]]& /@ coefficients]];
target[amplitude_,ratio_] := (Pi amplitude/(4 ratio))^2;
amp0=1/5;
csv[row_] := Print[StringRiffle[ToString[InputForm[N[#]]]&/@row,","]];
Print["DS-G97q cells_per_coarse_axis,damping_over_h,action,limit,coframe_average,average_limit"];
Do[
 c=target[amp0,ratio];
 avg=NIntegrate[Exp[-finite[amp0 u,n,ratio]],{u,0,1},
  WorkingPrecision->40,AccuracyGoal->17,PrecisionGoal->17];
 csv[{n,ratio,N[finite[amp0,n,ratio],32],c,avg,Sqrt[Pi] Erf[Sqrt[c]]/(2 Sqrt[c])}],
 {n,{4,16,64}},{ratio,{1/2,1,2}}];
Exit[0];
