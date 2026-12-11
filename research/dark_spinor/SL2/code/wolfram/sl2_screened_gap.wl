(* DS-B85. Replay with the installed Wolfram kernel using the commands
   in sl2_screened_gap_provenance.md. Use a Gaussian angular quadrature
   independent of the composite midpoint rule in the Rust calculation. *)
mass=3.; kf=2.; mu=kf^2/(2 mass); g2=0.16;
chi0=g2 4 mass kf/N[Pi]^2;
(* The large-transfer expansion avoids subtraction of two terms near 1/2.
   Small transfers use the analytic expansion about x=0, where x=q/(2 kF). *)
polarization=Compile[{{x,_Real}},Module[{factor},
 factor=If[x<0.0001,1.-x*x/3.,If[Abs[x-1.]<10.^-14,0.5,
 If[x>4.,Sum[x^(-2 j)/((2 j-1)(2 j+1)),{j,1,12}],
 0.5+(1.-x*x) Log[(1.+x)/Abs[1.-x]]/(4. x)]]];
 chi0 factor], CompilationOptions->{"InlineExternalDefinitions"->True}];
(* Compute Gauss-Legendre abscissas and weights on [-1,1]. Map them to
   either side of q=2 kF in the log-transfer integration variable. *)
order=18;
abscissas=N[t/.NSolve[LegendreP[order,t]==0,t,Reals]];
gradient=Evaluate[D[LegendreP[order,t],t]]/.t->#&;
weights=N[2./((1.-#^2) gradient[#]^2)& /@ abscissas];
screened=Compile[{{k,_Real},{p,_Real},{roots,_Real,1},{w,_Real,1}},
 Module[{smin=(k-p)^2,ds=4. k p,base,bottom,top,middle,y,s,x,total=0.,
   left=0.,right=0.},
 base=smin+chi0;
 bottom=Log[base]; top=Log[base+ds];
 middle=Min[top,Max[bottom,Log[16.+chi0]]];
 Do[left=If[part==1,bottom,middle]; right=If[part==1,middle,top];
  Do[y=(right-left)/2. roots[[j]]+(right+left)/2.;
   s=Max[0.,Exp[y]-chi0]; x=Sqrt[s]/4.;
   total+=(right-left)/2. w[[j]] (s+chi0)/(s+polarization[x]),
   {j,Length[roots]}],{part,2}];
 g2 total/ds],CompilationOptions->{"InlineExternalDefinitions"->True}];
massive[k_,p_]:=Sqrt[2.] g2 Log[1.+4 k p/((k-p)^2+0.64)]/(4 k p);
(* Use separately chosen mesh counts and shell extent. The near-shell
   weight includes p and the Jacobian of log(mu/|xi|); the tail is mapped
   to 0<t<1, with each midpoint strictly below infinity. *)
midpoints[lo_,hi_,n_] := Table[lo+(i-1/2)(hi-lo)/n,{i,n}];
shell[side_,x_,du_,jac_] := Module[{e=mu Exp[-x],p},
 p=Sqrt[2 mass (mu+side e)]; {p,e,mass p du jac/(4 Pi^2)}];
grid=Join[
 Flatten[Table[Join[
  Table[shell[sgn,x^2,4./18,2 x],{x,midpoints[0.,4.,18]}],
  Table[shell[sgn,x,102./79,1.],{x,midpoints[16.,118.,79]}]],
  {sgn,{-1,1}}],1],
 Table[With[{p=kf Sqrt[2.]+x/(1.-x)},
  {p,p^2/(2 mass)-mu,p^2/(4 Pi^2 (p^2/(2 mass)-mu) (1.-x)^2 44.)}],
  {x,midpoints[0.,1.,44]}]];
{momenta,energies,measure}=Developer`ToPackedArray /@ N[Transpose[grid]];
bmat=Developer`ToPackedArray[Outer[screened[#1,#2,abscissas,weights]&,momenta,momenta]];
amat=Developer`ToPackedArray[Outer[massive,momenta,momenta]];
(* A symmetric kernel before row weights is equivalent to this positive
   map. Terminate power iteration on the change of the normalized vector. *)
eigen[z_?NumericQ] := Module[{wt,current,nxt,lambda,charged,neutral,done=False},
 wt=measure Tanh[energies/(2 mu Exp[-z])];
 current=ConstantArray[1.,{2,Length[momenta]}];
 Do[{charged,neutral}=Map[wt #&,current];
  nxt={bmat.charged+amat.neutral,amat.charged};
  lambda=Max[nxt]; nxt=nxt/lambda;
  If[Max[Abs[nxt-current]]<2 10^-13,done=True;Break[]];
  current=nxt,{160}];
 If[done,lambda,Print["Power iteration failed"];Exit[1]]];
zroot=z/.FindRoot[eigen[z]==1.,{z,40.,60.},AccuracyGoal->8,PrecisionGoal->8];
If[Abs[eigen[zroot]-1.]>10^-7,Exit[2]];
Print["DS-B85 z_at_onset=",zroot," temperature_at_onset=",mu Exp[-zroot]];
Do[Print["z=",z," eigenvalue=",eigen[z]],{z,{20.,30.,40.,50.,60.,70.,80.}}];
Exit[0];
