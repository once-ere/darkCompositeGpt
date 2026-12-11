(* DS-B99f. Independently integrate the constant-gap reference tensor
   with a parabolic band and the vacuum-matched spatial contact. *)
g=3/100; m=3; kf=2; eta=2/25; q=9/20;
xi[r_] := (r^2-kf^2)/(2 m);
energy[r_] := Sqrt[xi[r]^2+g^2];
kernels[r_?NumericQ,x_?NumericQ] := Module[{ap,am,ep,em,u,d,c,contact},
  ap=xi[r]+q^2/(8 m)+r q x/(2 m);
  am=xi[r]+q^2/(8 m)-r q x/(2 m);
  ep=Sqrt[ap^2+g^2]; em=Sqrt[am^2+g^2]; u=ep+em;
  d=(1-(ap am+g^2)/(ep em))u/(eta^2+u^2);
  c=(1-(ap am-g^2)/(ep em))u/(eta^2+u^2);
  contact=g^2/energy[r]^3;
  r^2/(2 Pi^2) {d,(r x/m)^2(contact-c),r^2(1-x^2)/(2 m^2)(contact-c)}];
(* Independent Gaussian weights and an arctangent map for the radial tail. *)
rule[n_] := Module[{y,r,d},
  r=N[y/.NSolve[LegendreP[n,y]==0,y,Reals,WorkingPrecision->62],50];
  d=D[LegendreP[n,y],y];
  {N[(1+r)/2],N[(1/((1-#^2)(d/.y->#)^2)& /@ r)]}];
{nodes,weights}=rule[42];
cuts=N[{0,kf-q/2,kf,kf+q/2,3}];
vals=Total[Flatten[Table[
 w=weights[[j]]; t=nodes[[j]];
 If[k<Length[cuts], r=cuts[[k]]+(cuts[[k+1]]-cuts[[k]])t; u=w(cuts[[k+1]]-cuts[[k]]),
  r=Last[cuts]+Tan[Pi t/2]; u=w Pi/(2 Cos[Pi t/2]^2)];
 u weights[[i]] kernels[r,nodes[[i]]],
 {k,Length[cuts]},{j,Length[nodes]},{i,Length[nodes]}],2]];
contact=NIntegrate[r^2 g^2/(2 m Pi^2 energy[r](energy[r]+xi[r])),{r,0,kf,3,Infinity},
  WorkingPrecision->20,AccuracyGoal->10,PrecisionGoal->10];
If[Abs[q^2 vals[[2]]-eta^2 vals[[1]]]>10^-9,Exit[1]];
Print["Density, longitudinal, transverse at eta=.08 q=.45: ",N[vals,13]];
Print["Matched contact n/m: ",N[contact,13]];
