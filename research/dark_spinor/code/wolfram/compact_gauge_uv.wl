(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/compact_gauge_uv.wl
   Compare stdout with results/compact_gauge_uv_wolfram.txt. *)
(* Exact reduced discriminants and independent integrated scales. *)
Do[
 b=(21-8 n)/3;
 poly=22 x^2+(2 b-24)x+12;
(* Evaluate the minimal reduced beta coefficient in each adjoint case
   before comparing the analytic running scales. *)
 minimum=poly/.First[Solve[D[poly,x]==0,x]];
 If[!TrueQ[b>0 && minimum>0],Exit[1]];
 time[y_] := Integrate[1/poly,{x,1/2,y}];
 scale[t_] := 8 Pi^2/(b (2 Pi/5))(Exp[2 b t]-1);
 Print["DS-G76 adjoints=",n," b=",N[b,20]," min_reduced_beta=",N[minimum,20]];
 Print["DS-G77 adjoints=",n," log_scale_at_ratio_one=",N[scale[time[1]],22],
       " formal_pole_log_scale=",N[scale[time[Infinity]],22]];
,{n,{1,2}}];
