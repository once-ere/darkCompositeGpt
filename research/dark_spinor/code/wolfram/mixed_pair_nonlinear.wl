(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/mixed_pair_nonlinear.wl
   Compare stdout with results/mixed_pair_nonlinear_wolfram.txt. *)
(* Independent stationarity solves for the constant-shell plane-wave trial. *)
inverse=3 Pi/Log[5];
d0=Csch[inverse];
(* The primitive vanishes before the blocking threshold where absolute
   mismatch equals the gap. Use its values at both shifted endpoints for
   the angular average. *)
primitive[x_?NumericQ,d_?NumericQ] := Module[{a=Abs[x],r},
 If[a<=d,Return[0]]; r=Sqrt[a^2-d^2];
 Sign[x](r^3/3+d^2(r-a ArcSinh[r/d]))];
width[x_?NumericQ,d_?NumericQ] := Module[{a=Abs[x],r},
 If[a<=d,Return[0]]; r=Sqrt[a^2-d^2]; a r-d^2 ArcSinh[r/d]];
arcPrimitive[x_?NumericQ,d_?NumericQ] := Module[{a=Abs[x]},
 If[a<=d,Return[0]]; Sign[x](a ArcCosh[a/d]-Sqrt[a^2-d^2])];
blocked[d_?NumericQ,u_?NumericQ,b_?NumericQ] := (primitive[b+u,d]-primitive[b-u,d])/(2u);
(* Normalize the free energy to the normal branch and compute stationary
   conditions in both the gap amplitude and momentum displacement. *)
energy[d_?NumericQ,u_?NumericQ,b_?NumericQ] := d^2 (inverse-ArcSinh[1/(d d0)]-1/(1+Sqrt[1+(d d0)^2]))+b^2+u^2/3-blocked[d,u,b];
gapEquation[d_?NumericQ,u_?NumericQ,b_?NumericQ] := inverse-ArcSinh[1/(d d0)]+(arcPrimitive[b+u,d]-arcPrimitive[b-u,d])/(2u);
shiftEquation[d_?NumericQ,u_?NumericQ,b_?NumericQ] := 2u/3-((width[b+u,d]+width[b-u,d])/2-blocked[d,u,b])/u;
difference[d_?NumericQ,u_?NumericQ,b_?NumericQ] := energy[d,u,b]-(b^2-1/(1+Sqrt[1+d0^2]));
cross=FindRoot[{gapEquation[d,u,b]==0,shiftEquation[d,u,b]==0,difference[d,u,b]==0},
  {{d,24/100},{u,91/100},{b,706/1000}},WorkingPrecision->35];
sample=FindRoot[{gapEquation[d,u,73/100]==0,shiftEquation[d,u,73/100]==0},
  {{d,17/100},{u,91/100}},WorkingPrecision->35];
If[!(0<d<1 && 0<u<2 && 7/10<b<73/100 /. cross),Exit[1]];
Print["DS-B32 uniform_ff_cross=",N[b/.cross,17]," gap=",N[d/.cross,17]," shift=",N[u/.cross,17]," common_energy=",N[energy[d,u,b]/.cross,17]];
Print["DS-B33 sample=0.73 gap=",N[d/.sample,17]," shift=",N[u/.sample,17]," energy=",N[energy[d,u,73/100]/.sample,17]];
