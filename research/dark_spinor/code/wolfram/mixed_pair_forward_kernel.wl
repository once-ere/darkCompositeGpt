(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/mixed_pair_forward_kernel.wl
   Compare stdout with results/mixed_pair_forward_kernel_wolfram.txt. *)
(* Independent numerical quadrature of the unsplit radial logarithm. *)
v=1/5; alpha=1/10; kf=1; md=5; shell=1/50; a=1/10;
(* Set the benchmark shell gap and use it to define the low-momentum scale
   qstar. The static dielectric coefficient follows from the small-
   transfer density expansion. *)
gap=shell/Sinh[3 Pi/Log[5]];
qstar=a gap/v;
s=shell/Sqrt[shell^2+gap^2];
c=(s-s^3/3)/12;
eps=1+2 (4 Pi alpha) (md kf/(2 Pi^2)) c (v/gap)^2;
onshell[r_] := Log[(1+r^2)/r^2];
(* Integrate the transverse radial logarithm after angular reduction. A
   second positive-regulator integral checks the limiting expression
   directly. *)
limit=NIntegrate[-2 Log[z]/Sqrt[1+a^2 z^2],{z,0,1},WorkingPrecision->34,AccuracyGoal->20,MaxRecursion->20];
regulated=NIntegrate[Log[(1+10^-10)/(z^2+10^-10)]/Sqrt[1+a^2 z^2],
    {z,0,10^-5,1},WorkingPrecision->34,AccuracyGoal->20,MaxRecursion->20];
If[Abs[limit-1.998891875627]>10^-8 || !TrueQ[0<limit-regulated<4 10^-5],Exit[1]];
Print["DS-B42 epsilon=",N[eps,22]," q_star_over_mz=",N[qstar,22]," log_increment_per_decade=",N[onshell[10^-6]-onshell[10^-5],22]];
Print["DS-B43 radial_dimensionless_limit=",N[limit,22]," residual_at_1e_5=",N[limit-regulated,22]," radial_row=",N[a limit/(2 kf^2 eps),22]];
