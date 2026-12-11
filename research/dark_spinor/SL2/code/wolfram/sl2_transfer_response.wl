(* DS-B99. Integrate the polar angle symbolically, then cross-check the
   one-dimensional loop against an independent two-dimensional response. *)
angular = Assuming[z>0, Integrate[#/(1+z^2 x^2),{x,0,1}]]& /@ {1,x^2};
target={ArcTan[z]/z,(1-ArcTan[z]/z)/z^2};
If[FullSimplify[angular-target,z>0]=!={0,0},Exit[1]];
Print["Angular moments: ",angular];
frequencyFeedbackReplay=True;
Get[FileNameJoin[{DirectoryName[$InputFileName],"sl2_temporal_gap_response.wl"}]];
f0[z_] := ArcTan[z]/z;
f2[z_] := (1-f0[z])/z^2;
oneDim[e_,q_] := Module[{b,w,ww,rho,tr},
  b[n_?NumericQ] := Sqrt[(n+e/2)^2+gap[n+e/2,1]^2]+Sqrt[(n-e/2)^2+gap[n-e/2,1]^2];
  (* The previous kernel includes one half for the full-line trace.
     Evenness doubles its positive-frequency half. *)
  w[n_?NumericQ] := 2 kernel[n,e,0,1];
  ww[n_?NumericQ] := velocity q/b[n];
  rho=normalChi (velocity q)^2 NIntegrate[w[n] f2[ww[n]],{n,0,Infinity},
      WorkingPrecision->25,AccuracyGoal->11,PrecisionGoal->11];
  tr=If[e===0,0,3 dia e^2/2 NIntegrate[w[n](f0[ww[n]]-f2[ww[n]]),{n,0,Infinity},
      WorkingPrecision->25,AccuracyGoal->11,PrecisionGoal->11]];
  {rho,tr}];
Do[
  val=oneDim[e,2/5];
  direct=Take[response[e,2/5,1],2];
  If[Max[Abs[val-direct]]>10^-9,Exit[2]];
  Print["Frequency and one-dimensional response: ",N[Join[{e},val],14]],
  {e,{0,9/100}}];
zprobe=(2/3)(2/5)/(2/25);
Print["Analytic normal-state benchmark: ",N[{
  normalChi (1-f0[zprobe]),3 dia (f0[zprobe]-f2[zprobe])/2},14]];
