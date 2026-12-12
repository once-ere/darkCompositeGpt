(* Time-only spectrum from the exact lapse reparametrization. *)
length = Integrate[1+Abs[Sin[2 Pi t]],{t,0,1}];
If[FullSimplify[length-(1+2/Pi)]=!=0,Exit[1]];
(* Differentiate the log determinant in squared mass. The periodic
   oscillator Green function has diagonal C(0)=Coth[L m/2]/(2 m).
   This integrates to the hyperbolic sine formula, with the
   mass-independent constant killed by the four coefficients. *)
c = {1,-3,3,-1};
masses = Sqrt[Table[49/100+25 j/4,{j,0,3}]];
res = 4 c.Log[2 Sinh[length masses/2]];
Print["Proper time period: ",N[length,16]];
Print["First nonzero temporal frequency: ",N[2 Pi/length,16]];
Print["Zero-spatial-mode subtracted log determinant: ",N[res,16]];
