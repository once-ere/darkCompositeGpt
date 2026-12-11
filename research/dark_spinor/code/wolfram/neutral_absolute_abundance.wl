(* DS-G99a. Proper-time recurrence and independent pole normalization. *)
mass=1/10; cutoff=1000; a=3/(4 Pi^2);
j[n_,z_]:=ExpIntegralE[n,z];
invG=a j[2,mass^2]/(5/4);
sigma=x/.FindRoot[invG-a j[2,mass^2+x^2]==0,{x,1/4,3/10},WorkingPrecision->24];
e2=mass^2+sigma^2;
z=3/(8 Pi^2) NIntegrate[ExpIntegralE[1,e2-4 sigma^2 u(1-u)],{u,0,1},WorkingPrecision->20];
v=cutoff^4(sigma^2 invG/2+a/2(j[3,e2]-j[3,mass^2]));
pole=2 cutoff sigma;
If[Abs[z-.116370117415]>10^-10 || Abs[pole-531.432852111]>10^-6,Exit[1]];
Print["DS-G99a pole=",N[pole,12]," Z=",N[z,12]," deltaV=",N[v,12]];
(* DS-G99b. Integrate both finite one-loop triangle form factors directly. *)
tau=sigma^2/e2;
sFactor=4 NIntegrate[(1-4 x y)/(1-4 tau x y),{x,0,1},{y,0,1-x},WorkingPrecision->20];
pFactor=4 NIntegrate[1/(1-4 tau x y),{x,0,1},{y,0,1-x},WorkingPrecision->20];
pref=(1/10)/(Pi cutoff e2 Sqrt[z]);
width=pole^3 pref^2(sigma^2 sFactor^2+mass^2 pFactor^2)/(64 Pi);
If[Abs[width-.34327092901]>10^-9,Exit[1]];
Print["DS-G99b scalar_form=",N[sFactor,12]," pseudoscalar_form=",N[pFactor,12]," width=",N[width,12]];
(* DS-G99c. Independent Bose-Bessel sum for the initial equilibrium yield. *)
td=50; tg=100; gstar=10675/100;
number=pole^2 td/(2 Pi^2) Sum[BesselK[2,k pole/td]/k,{k,1,12}];
yield=number/((2 Pi^2/45)gstar tg^3);
If[Abs[yield-1.682883599077 10^-7]>10^-16,Exit[1]];
Print["DS-G99c equilibrium_yield=",N[yield,12]];
(* DS-G99b exact polarization contraction, checked with the tensor itself. *)
eps=Normal[LeviCivitaTensor[4]];
k1={1,0,0,1}; k2={1,0,0,-1}; metric=DiagonalMatrix[{1,-1,-1,-1}];
basis={{0,1,0,0},{0,0,1,0}};
dot[a_,b_]:=a.metric.b;
scalar[e_,f_]:=dot[k1,k2] dot[e,f]-dot[k1,f] dot[k2,e];
dual[e_,f_]:=Sum[eps[[i,j,k,l]] k1[[i]]e[[j]] k2[[k]]f[[l]],{i,4},{j,4},{k,4},{l,4}];
interference=Total[Flatten[Table[scalar[e,f] dual[e,f],{e,basis},{f,basis}]]];
If[interference!=0,Exit[1]];
Print["DS-G99b polarization_interference=",interference];
(* DS-G99c exact late matter-plus-vacuum time interval and thermal bound. *)
h0=100 (674/1000)/(30856775814913673*1000) (6582119569/10^34);
vfrac=685/1000; mf=1-vfrac;
dt=2/(3 h0 Sqrt[vfrac]) (ArcSinh[Sqrt[vfrac/mf]]-ArcSinh[Sqrt[vfrac/mf]/2^(3/2)]);
tdmax=2348/10^16;
pref=(Sqrt[2]/2)^3/(Pi^2 (2 Pi^2 (391/100)/45));
logTherm=Log[2 pref]-pole/(Sqrt[2] tdmax);
absolute=(Max[logTherm,-width dt/2]+Log[2 (28912/10)/(1053672/10^11) pole])/Log[10];
If[Abs[absolute/10^14+6.950557156]>10^-7,Exit[1]];
Print["DS-G99c independent_late_log10_omega_upper=",N[absolute,12]];
referenceVacuum=3 h0^2 (12209 10^15)^2 vfrac/(8 Pi);
If[Abs[(referenceVacuum/Abs[v])/10^-55-1.11]>.02,Exit[1]];
Print["DS-G99a friedmann_reference_density=",N[referenceVacuum,12],
      " ratio_to_contact_difference=",N[referenceVacuum/Abs[v],12]];
