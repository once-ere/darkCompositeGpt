(* DS-B99p. Independently maximize the required stabilizing coefficients
   using the analytic scalar loop and adaptive vector quadrature. *)
m2 = 1/4; a = 1/20; b = 1/50; c = 1/100;
scalar[s_] := (Sqrt[1+4m2/s] ArcSinh[Sqrt[s/(4m2)]]-1)/(4 Pi^2);
vector[s_?NumericQ] := NIntegrate[x(1-x) Log[1+s x(1-x)/m2],
  {x,0,1}, WorkingPrecision->22, PrecisionGoal->16]/(2 Pi^2);
amp[s_?NumericQ] := ((1+4m2/s) scalar[s]-b-a/s)/s;
phase[s_?NumericQ] := (scalar[s]-b)/s;
transverse[s_?NumericQ] := (vector[s]-c)/s;
maxima = Table[FindMaximum[f[s], {s,10,1/20,200},
  WorkingPrecision->22, PrecisionGoal->10], {f,{amp,phase,transverse}}];
Print["Threshold and transfer: ",N[maxima,13]];

(* Time covariance at spatial momentum one, using the half-line
   directly rather than the compactified Rust integration coordinate. *)
pair = 2 Max[maxima[[1,1]],maxima[[2,1]]];
prop[q_?NumericQ] := With[{s=1+q^2}, 1/(s (b-scalar[s]+pair s))];
timeValue = NIntegrate[prop[q],{q,0,Infinity}, WorkingPrecision->20,
  PrecisionGoal->12]/Pi;
curvature = -NIntegrate[q^2 prop[q],{q,0,Infinity}, WorkingPrecision->20,
  PrecisionGoal->12]/Pi;
Print["Pair coefficient, time value, curvature, determinant coefficient: ",
 N[{pair,timeValue,curvature,timeValue curvature},13]];
