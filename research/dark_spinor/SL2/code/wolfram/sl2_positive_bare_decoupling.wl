(* DS-B99y. Independent positive Pauli–Villars integrals at s=1,
   using the exact bare coefficients prior to canonical normalization. *)
m2=1/4;
Do[
 lam=10^n; z=Log[lam^2/m2]/(16Pi^2);
 d=m2+x(1-x);
 kernel=Log[1+lam^4/(d(d+2lam^2))]/(16Pi^2);
 j=NIntegrate[kernel,{x,0,1},WorkingPrecision->35,PrecisionGoal->20];
 jt=NIntegrate[x(1-x)kernel,{x,0,1},WorkingPrecision->35,PrecisionGoal->20];
 Print["Log10 Lambda=",n," canonical inverses=",N[
  {(1+2(1+4m2)j)/(2z),(1+2j)/(2z),(1+8jt)/(4z/3)},17]],
 {n,{1,4,12,32}}
];

(* Evaluate the limiting scaled first gauge exchange directly in the
   original radial momentum. The two Dirac traces are combined under
   the integral so that the zero-momentum subtraction is retained. *)
ff[k_?NumericQ,a_?NumericQ]:=Module[{c=Cos[a]^2,b=Sin[a]^2/3,d0,dd,den,z},
 d0=k^2+m2; dd=2d0+1-4k^2 c; den=(d0+1)^2-4k^2 c;
 z=(-2-2(b+c)-(2d0-6k^2)(b-c) dd/d0^2)/den;
 k Sin[a]^2 z/(2Pi^3)
];
ans=NIntegrate[ff[k,a],{k,0,1,4,Infinity},{a,0,Pi/2},
 WorkingPrecision->23,AccuracyGoal->9,PrecisionGoal->8,MinRecursion->2];
Print["Unit massless exchange transverse trace: ",N[ans,17]];
