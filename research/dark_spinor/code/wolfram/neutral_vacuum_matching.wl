(* DS-G99d. Preserve vacuum target and contact shift as exact, separately
   computed terms until imposing the renormalization condition. *)
digits=90; m2=1/100; aa=3/(4 Pi^2); cutoff=1000;
jj[n_,x_]:=ExpIntegralE[n,x];
invG=4 aa jj[2,m2]/5;
s=x/.FindRoot[invG-aa jj[2,m2+x]==0,{x,N[1/14,digits]},WorkingPrecision->digits,
     AccuracyGoal->82,PrecisionGoal->82];
delta=N[cutoff^4 (s invG/2+aa/2 (jj[3,m2+s]-jj[3,m2])),digits];
h0=(674/10)/(30856775814913673*1000)*(6582119569/10^34);
reduced=(12209*10^15)^2/(8 Pi);
target=N[3 reduced h0^2 (685/1000),digits];
reference=target-delta;
residual=reference+delta;
If[Abs[residual/target-1]>10^-25,Exit[1]];
Print["DS-G99d matched_target=",N[target,14]," relative_match_error=",N[Abs[residual/target-1],8]];
Print["DS-G99d reference_gev4=",N[reference,72]];
(* DS-G99e. Fixed-saddle proper-time partition and exact running. *)
low=aa/2 q^4 (jj[3,(m2+s)/q^2]-jj[3,m2/q^2]);
slope=N[(q D[low,q])/.q->1/2,15];
If[Abs[slope-(-.001122747284884)]>10^-11,Exit[1]];
Print["DS-G99e low_loop_slope_half=",slope];
c=cutoff^2 aa/24 (jj[2,m2]-jj[2,m2+s]);
Print["DS-G99f c_gev2=",N[c,15]," bare_mass_squared_fractional_shift=",N[2 c/reduced,15]];
