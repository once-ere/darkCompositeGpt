(* Integrate the combined four-mass difference directly in
   y=|p|^2/M^2. The rational forms keep the tails well conditioned. *)
vol[eps_] := NIntegrate[y Log[1-(2(y+eps)+3)/((y+eps+1)^3 (y+eps+3))],
 {y,0,eps+1/100,1,10,Infinity}, WorkingPrecision->30,AccuracyGoal->17];
gap[eps_] := NIntegrate[6 y/Product[y+eps+j,{j,0,3}],
 {y,0,eps+1/100,1,10,Infinity},WorkingPrecision->30,AccuracyGoal->17];
quart[eps_] := NIntegrate[6 y Sum[1/(y+eps+j),{j,0,3}]/Product[y+eps+j,{j,0,3}],
 {y,0,eps,eps+1/100,1,10,Infinity},WorkingPrecision->30,AccuracyGoal->17];
v0=-vol[0]/(8 Pi^2);
g0=gap[0]/(8 Pi^2);
If[Abs[v0-(9 Log[3]-12 Log[2])/(16 Pi^2)]>10^-14 ||
   Abs[g0-(6 Log[2]-3 Log[3])/(8 Pi^2)]>10^-14,Exit[1]];
Print["Limits: ",N[{v0,g0,1/(8 Pi^2)},15]];
Do[
 eps=(49/100)/scale^2;
 Print["M=",scale,": ",N[{-vol[eps]/(8 Pi^2),gap[eps]/(8 Pi^2),
   quart[eps]/(8 Pi^2 Log[scale^2])},14]];
 ,{scale,{10,100,1000}}];
