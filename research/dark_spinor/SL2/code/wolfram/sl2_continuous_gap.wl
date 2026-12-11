(* DS-B95. Independent Gaussian quadrature for the four transformed
   coordinates. Fixed density of states and a scalar shell gap. *)
rule[n_] := Module[{r,d},
 r=N[x/.NSolve[LegendreP[n,x]==0,x,Reals,WorkingPrecision->32],16];
 d=D[LegendreP[n,x],x];
 {N[(1+r)/2],N[(1/((1-#^2)(d/.x->#)^2)& /@ r)]}];
{radial,radialWeights}=rule[24];
{angles,angleWeights}=rule[24];
{transfers,transferWeights}=rule[30];
{patch,patchWeights}=rule[36];
(* Compile the quadrature loops to the Wolfram virtual machine. Resolve
   the small angular scale with x=xscale sinh(t) and a Gaussian Jacobian. *)
projection=Compile[{{lg,_Real},{omega,_Real},{rg,_Real,1},{rw,_Real,1},
 {ag,_Real,1},{aw,_Real,1},{tg,_Real,1},{tw,_Real,1},{pg,_Real,1},{pw,_Real,1}},
 Module[{gap=0.1 Exp[-lg],span,coord,u,xi,en,nu,nu2,p,pm,low,high,width,s,
   chi,cur,scaled,alpha,num,extent,t,x,weight,x2,z,root,h,f,raw,density,trans,
   lsum=0.,tsum=0.,pi=N[Pi],v=2./3.,dos=3./N[Pi]^2,sgn=1., cases=1},
 (* DS-B96. At nonzero outgoing frequency average the two signs of the
    internal frequency, while leaving its anomalous weight unchanged. *)
 cases=If[omega==0.,1,2];
 span=ArcSinh[0.1/gap]; scaled=1./(4 gap gap);
 Do[coord=rg[[i]]; u=span coord^2;
  xi=gap Sinh[u]; en=gap Cosh[u];
  Do[nu=en Tan[pi ag[[j]]/2.];
   Do[nu2=(nu+If[branch==1,-omega,omega])^2;
   Do[sgn=If[side==1,1.,-1.];
    p=Sqrt[4.+6. sgn xi]; pm=2.+p;
    low=2. Log[6. xi/pm]; high=2. Log[pm]; width=high-low;
    Do[s=Exp[low+width tg[[k]]]; chi=0.;cur=0.;
     alpha=nu2 scaled; num=v v s scaled;
     extent=ArcSinh[Sqrt[num/(1.+alpha)]];
     Do[t=extent pg[[a]]; x=Sqrt[(1.+alpha)/num] Sinh[t];
      weight=pw[[a]] extent Sqrt[(1.+alpha)/num] Cosh[t];
      x2=x*x; z=alpha+num*x2; root=Sqrt[z];
      h=If[z<0.001,2./3.+z(-8./15.+z(16./35.-z 128./315.)),
       (1.-ArcSinh[root]/(root Sqrt[1.+z]))/z];
      chi+=weight num x2 h;
      cur+=weight 1.5 (1.-x2) alpha h,{a,Length[pg]}];
     f=0.7/(1.+nu2/0.0225); raw=1./(s+nu2)+f;
     density=1./(s+0.32 dos chi);
     trans=raw/(1.+raw (0.32 dos v v/3.) cur);
     weight=rw[[i]] span coord aw[[j]] tw[[k]] width 0.16 dos s/(8. p cases);
     lsum+=weight*density;
     tsum+=weight*0.5*v*v*trans,{k,Length[tg]}],{side,2}],{branch,cases}],{j,Length[ag]}],
  {i,Length[rg]}];
 {lsum,tsum}]];
evaluate[z_?NumericQ,omega_:0.] := projection[N[z],N[omega],radial,radialWeights,angles,angleWeights,
 transfers,transferWeights,patch,patchWeights];
If[!TrueQ[externalFrequencyReplay],
root=z/.FindRoot[Total[evaluate[z]]==1.,{z,25.,32.},AccuracyGoal->6];
If[Abs[Total[evaluate[root]]-1.]>10^-5,Exit[1]];
csv[row_] := Print[StringRiffle[ToString[InputForm[N[#]]]&/@row,","]];
Print["DS-B95 Gaussian mesh root,log_gap,gap,longitudinal,transverse"];
csv[Join[{root,0.1 Exp[-root]},evaluate[root]]];
Print["DS-B95 log_gap,longitudinal,transverse"];
Do[csv[Join[{z},evaluate[z]]],{z,{8,24,32}}];
Exit[0]];
