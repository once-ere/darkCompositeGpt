(* Run from research/dark_spinor in Terminal:
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script code/wolfram/kinetic_energy_moment.wl
   Compare stdout with results/kinetic_energy_moment_wolfram.txt. *)
(* Independent local IDA solve at the CVODE-fitted mass. *)
m=17204.444930; a=.1; mpl=1.2209*10^19; xi0=.5; gg=106.75;
late=xi0 (3.91/gg)^(1/3);
xeq=m/(late (0.8*10^-9)); xnow=m/(late (2.348*10^-13));
ell=Sqrt[Pi/45] Sqrt[gg] mpl (19 Pi a^2/9)/(xi0 m);
sstep[t_?NumericQ,c_,w_] := With[{z=Clip[(1+Log[t/c]/w)/2,{0,1}]},z^2(3-2z)];
common[t_?NumericQ] := 20.5 sstep[t,40,.65]+24.5 sstep[t,.8,.65]+
  44.5 sstep[t,.055,.65]+6.5 sstep[t,.027,.55];
(* Compute the visible effective counts, dark-to-visible temperature
   ratio, and Hubble expansion for the moment equation at inverse dark
   temperature x. *)
bg[x_?NumericQ] := Module[{d=m/x,gs,gr,r,mt,ve,g,h},
  gs=3.91+6.84 sstep[d,.00015,.65]+common[d];
  gr=3.36+7.39 sstep[d,.00015,.65]+common[d];
  r=xi0 (gs/gg)^(1/3); mt=(3.36+2 late^4)(r/late)^4 x/xeq;
  ve=mt (.685/.315)(x/xnow)^3; g=gr+2 r^4+mt+ve;
  h=Sqrt[4 Pi^3 g/45](d/r)^2/mpl;
  {4 (Pi^2/15) d^4 (8 Pi a^2/(3 m^2))/(3 m h),gs/gg xi0/r Sqrt[gg/g]}
];
yEq[x_?NumericQ] := 6 (x/(2 Pi))^(3/2) Exp[-x] xi0^3/(2 Pi^2 gg/45);
sInt[t_?NumericQ] := Module[{c=Pi a Exp[t/2]},
  2 c/Sqrt[Pi] + NIntegrate[If[z==0,0,4/Sqrt[Pi] z^2 Exp[-z^2] (c/z)/(Exp[c/z]-1)],
     {z,0,9},AccuracyGoal->9]
];
(* Tabulate the Maxwell integral on log inverse-temperature nodes and use
   the Coulomb large-argument limit for late times. *)
interp=Interpolation[Table[{t,sInt[t]},{t,2.4,12,.04}],InterpolationOrder->3];
enh[t_?NumericQ] := If[t>=11.96,2 Pi a Exp[t/2]/Sqrt[Pi],interp[t]];
rate[t_?NumericQ] := bg[Exp[t]][[1]];
fac[t_?NumericQ] := bg[Exp[t]][[2]] Exp[-t];
rev[t_?NumericQ,u_?NumericQ] := If[t<Log[100],enh[t](ell yEq[Exp[t]] u)^2,0.];
switch=t/.FindRoot[rate[t]==500,{t,10}];
kinetic=t/.FindRoot[rate[t]==1,{t,14}];
method={"EquationSimplification"->"Residual","TimeIntegration"->"IDA"};
pre=NDSolveValue[{u'[t]==fac[t](enh[t]-rev[t,u[t]]),u[Log[14.]]==1/(ell yEq[14.])},
    u,{t,Log[14.],switch},Method->method,AccuracyGoal->11,PrecisionGoal->9,MaxSteps->100000];
(* Evolve rescaled inverse yield and log kinetic-temperature ratio
   together with IDA. The last term in the temperature equation is the
   annihilation energy moment. *)
sol=NDSolveValue[{u'[t]==fac[t] enh[t-w[t]],w'[t]==-1+2 rate[t](Exp[-w[t]]-1)+fac[t] enh[t-w[t]]/(6 u[t]),
 u[switch]==pre[switch],w[switch]==-Log[1+1/1000.]},{u,w},{t,switch,Log[xnow]},
 Method->method,AccuracyGoal->11,PrecisionGoal->9,MaxSteps->100000];
yFinal=1/(ell sol[[1]][Log[xnow]]);
omega=2891.2/1.053672*10^5 m yFinal;
If[Abs[omega-0.12]>3*10^-6 || Abs[m/Exp[kinetic]-.0235491]>2*10^-6,Exit[1]];
Print["DS-G85 IDA omega_h2=",omega," dark_kinetic_crossing_gev=",m/Exp[kinetic]," total_yield=",yFinal];
Print["DS-G79 late_temperature_ratio=",late," delta_neff=",(8/7)(11/4)^(4/3)late^4];
