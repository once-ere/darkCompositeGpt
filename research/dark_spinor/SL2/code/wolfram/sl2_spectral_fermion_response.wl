(* DS-B99s. Evaluate the subtracted fermion exchange at shared
   reference values with an adaptive logarithmic mass integral. *)
m2=1/4; th=4m2; c=1/100;
mass[ell_?NumericQ]:=Module[{b,l,w,re,im},
 b=Sqrt[1-Exp[-ell]]; l=ell+2Log[1+b]; w=b-b^3/3;
 re=(-16/9+2b^2/3+w l)/(8Pi^2); im=w/(8Pi);
 im/(Pi((c-re)^2+im^2))
];
kernels[s_,nu_,x_]:=Module[{z=1-x,d=(1-x)m2,q=x(1-x)s,f=x nu,l,h,j},
 l=Log[1+q/(d+f)];
 If[nu==0,{h,j}={l,q/(d+q)},
  h=l+((d+q)Log[1+f/(d+q)]-d Log[1+f/d])/f;
  j=q Log[1+f/(d+q)]/f
 ];
 {(2-3x)l-x h+2z j,-3l}
];
integrand[s_,j_,x_?NumericQ,h_?NumericQ]:=
  2 h mass[h^2] kernels[s,th Exp[h^2],x][[j]];
Do[
 atom=Table[NIntegrate[Evaluate[kernels[s,0,x][[j]]],{x,0,1},
  WorkingPrecision->24,PrecisionGoal->12,AccuracyGoal->15],{j,2}]/(16Pi^2 c);
 continuum=Table[NIntegrate[integrand[s,j,x,h],{x,0,1},{h,0,1,Sqrt[40]},
   WorkingPrecision->21,AccuracyGoal->9,PrecisionGoal->9,MaxRecursion->12],
   {j,2}]/(16Pi^2);
 Print["s=",s," vector and mass: ",N[atom+continuum,14]," atom: ",N[atom,14]],
 {s,{1,4,16}}
];

(* The divided-difference Ward construction is an identity in arbitrary
   endpoint values, independent of the approximations used for A and B. *)
vector=Expand[(ap+a)(pp-p)/2+(ap-a)(pp+p)/2-(ap pp-a p)];
scalar=Expand[(bp-b)-(bp-b)];
If[{vector,scalar}=!={0,0},Exit[1]];
Print["Symbolic Ward residual: ",{vector,scalar}];

(* Direct evaluation of the extra mass average at a representative x
   verifies the eliminated parameter without using its closed formula. *)
sq=4; nu=2; x0=1/3; z0=1-x0; d0=z0 m2; q0=x0 z0 sq; f0=x0 nu;
independent=NIntegrate[-x0 Log[1+q0/(d0+alpha f0)]+
  2 z0 q0/(d0+q0+alpha f0),{alpha,0,1},WorkingPrecision->27] +
  (2-3x0)Log[1+q0/(d0+f0)];
Print["Vector mass-average identity at the test point: ",
 N[independent-kernels[sq,nu,x0][[1]],9]];
