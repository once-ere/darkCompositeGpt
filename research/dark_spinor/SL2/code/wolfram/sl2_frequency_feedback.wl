(* DS-B98. Independently solve the two coupled gap coefficients using
   the adaptive frequency and angle integration of DS-B97. *)
frequencyFeedbackReplay=True;
Get[FileNameJoin[{DirectoryName[$InputFileName],"sl2_temporal_gap_response.wl"}]];
pairingScale=3/500;
omegaShell=1/10;
transfer=2/25;
qProbe=2/5;
coupling=(4/25) 3/Pi^2;
basis[n_] := n^2/(pairingScale^2+n^2);
(* Divide the anomalous moment by the zero-frequency gap. The angle
   integrates the pairing shell analytically before integrating frequency. *)
pairMoment[base_,shape_,power_] := Module[{energy,profile},
  profile[n_] := base (1+shape basis[n]);
  energy[n_] := Sqrt[n^2+profile[n]^2];
  NIntegrate[(2/Pi) ArcTan[omegaShell/energy[n]] profile[n] basis[n]^power/(base energy[n]),
    {n,0,base,pairingScale,omegaShell,Infinity},WorkingPrecision->24,
    AccuracyGoal->12,PrecisionGoal->12]];
(* Cache the last residual vector, since FindRoot evaluates each
   component separately at the same candidate. *)
last={};
residual[loga_?NumericQ,shape_?NumericQ] := Module[{base=Exp[loga],screen},
  If[last==={loga,shape},Return[lastValue]];
  screen=Block[{a=base,rolloff=pairingScale},response[transfer,qProbe,shape]];
  last={loga,shape};
  lastValue={coupling screen[[3]] pairMoment[base,shape,0]-1,
             coupling velocity^2/2 screen[[4]] pairMoment[base,shape,1]-shape}];
first[loga_?NumericQ,shape_?NumericQ] := residual[loga,shape][[1]];
second[loga_?NumericQ,shape_?NumericQ] := residual[loga,shape][[2]];
solution=FindRoot[{first[l,r]==0,second[l,r]==0},
  {{l,N[Log[37/10000],30]},{r,N[43/200,30]}},WorkingPrecision->30,
  AccuracyGoal->8,PrecisionGoal->8,MaxIterations->15];
base=Exp[l/.solution]; ratio=r/.solution;
check=residual[l/.solution,ratio];
If[Max[Abs[check]]>10^-7 || !TrueQ[base>0&&ratio>0],Exit[1]];
Print["a, b/a, infinity-gap: ",N[{base,ratio,base(1+ratio)},13]];
Print["chi, K_T, D00, W_T, Z_T: ",N[Block[{a=base,rolloff=pairingScale},
  response[transfer,qProbe,ratio]],13]];
Print["Residuals: ",N[check,9]];
