(* DS-B96. Independent Gaussian quadrature of the outgoing-frequency
   residual, and an arbitrary-precision evaluation of its large-frequency
   limit. All model parameters match DS-B95. *)
externalFrequencyReplay=True;
Get[FileNameJoin[{DirectoryName[$InputFileName],"sl2_continuous_gap.wl"}]];
logGap=14319/500;
delta=(1/10) Exp[-logGap];
csv[row_] := Print[StringRiffle[ToString[InputForm[N[#]]]& /@ row,","]];
Print["omega_over_gap,omega,longitudinal,transverse,total"];
Do[
  values=evaluate[logGap,N[ratio delta]];
  csv[Join[{ratio,ratio delta}, values, {Total[values]}]],
  {ratio,{0,1,100,10000,1/(10 delta),10/delta}}];
(* The internal frequency and transferred momentum are already integrated.
   Regularize the remaining endpoint logarithm with u=length*t^2. *)
length=ArcSinh[1/(10 delta)];
kernel[t_?NumericQ,sgn_] := Module[{e=delta Sinh[length t^2], p},
  p=Sqrt[4+6 sgn e];
  2 length t (4 Log[2+p]-2 Log[6 e]) (4/25) (3/Pi^2)/(16 p)];
answer=Total[(NIntegrate[kernel[t,#],{t,0,1},WorkingPrecision->35,
    AccuracyGoal->20,PrecisionGoal->20]&)/@{-1,1}];
bound=(4/25) (3/Pi^2)/(8 Sqrt[23/5]) length *
  (4 Log[2+Sqrt[17/5]]-2 Log[3 delta]-length);
If[!TrueQ[answer>bound>1],Exit[1]];
Print["Large-frequency ratio: ",N[answer,16]];
Print["Analytic lower bound: ",N[bound,16]];
Exit[0];
