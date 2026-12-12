(* DS-G98e. Independently compute the radial limit by a beta integral
   and enumerate small spatial spheres directly using signed labels. *)
limit = N[Beta[1/11, 9/22]/(88 Pi^2), 16];
direct = NIntegrate[x/Sqrt[1+x^22]/(4 Pi^2), {x,0,1,Infinity},
   WorkingPrecision -> 24, PrecisionGoal -> 13];
If[Abs[direct-limit] > 10^-13, Exit[1]];
Print["Asymptotic scaled variance: ", limit];

(* A compiled cube sweep gates each signed spatial mode by its radius.
   Time frequencies are summed by the exact oscillator formula. *)
variance = Compile[{{n, _Integer}},
 Module[{radius=4 n, r2, omega, total=0., shape=N[n]^(-22)},
  Do[
   r2=x*x+y*y+z*z;
   If[r2<=radius^2,
    omega=Sqrt[1.+r2+shape N[r2]^12];
    total+=1./(2. omega Tanh[4. omega])],
   {x,-radius,radius},{y,-radius,radius},{z,-radius,radius}];
  total/(2. Pi)^3]];
Do[Print["N, variance, scaled variance: ", {n, variance[n], variance[n]/n^2}], {n,{2,4,8,16}}];
