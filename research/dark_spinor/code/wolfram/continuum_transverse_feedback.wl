(* DS-B75 and DS-B76. From the repository root, run the two lines below.
   kernel=/Applications/Wolfram.app/Contents/MacOS/WolframKernel
   "$kernel" -noprompt -script research/dark_spinor/code/wolfram/continuum_transverse_feedback.wl
   Compare stdout with continuum_transverse_feedback_wolfram.txt in research/dark_spinor/results. *)
(* Independent forward residual at the archived infinite-radial projected saddle. *)
ClearAll["Global`*"];
(* Read the finite fermion-frequency profile from the archived Rust run.
   Only validated numeric fields are converted to expressions. *)
profilePath=Environment["DARK_FEEDBACK_PROFILE"];
If[!StringQ[profilePath],
 profilePath=FileNameJoin[{Directory[],"research","dark_spinor","results",
       "continuum_transverse_feedback_profile_rust.csv"}]];
stream=OpenRead[profilePath];
tableFields=StringSplit[#,","]& /@ Rest[ReadList[stream,String]];Close[stream];
If[!And@@(StringMatchQ[#,NumberString]& /@ Flatten[tableFields]),Exit[1]];
tab=Map[ToExpression,tableFields,{2}];
num=Length[tab]; If[num=!=32,Exit[1]];
phi=tab[[All,3]]; zz=tab[[All,4]]; ref=tab[[1,6]];
temp=.006; mu=.7356548841607255; mass=3.; kf=Sqrt[2 mass mu]; strength=.042;
w[k_]:=1/(1+((k^2-kf^2)/2)^2);
xi[k_]:=k^2/(2mass)-mu;
fn[n_]:=(2 n+1)Pi temp;
bn[m_]:=2m Pi temp;
grid[pan_] := Module[{x=(Range[pan]-1/2)/pan},
   Transpose[N[{Join[kf x,kf+x/(1-x)],Join[ConstantArray[kf/pan,pan],1/(pan (1-x)^2)]}]]];
{ks,dk}=Transpose[grid[48]];
measure=ks^2 dk/(2 Pi^2);
form=w[ks]; eps=xi[ks]; ener=Sqrt[eps^2+(form ref)^2];
f[k_]:=With[{r=If[Abs[k]/temp>700,0.,Exp[-Abs[k]/temp]]},r/(1+r)];
filling=MapThread[
 If[#1>0,#2^2/(#3 (#3+#1)),1-#1/#3]+2#1/#3 f[#3]&,
 {eps,form ref,ener}];
s0=Total[measure form^2 ref Tanh[ener/(2temp)]/(2ener)];
(* Begin with the reference occupations and update the density by
   subtracting the reference propagator inside the retained window. *)
density=measure.filling;
anomaly=Table[0.,{3num}]; normal=anomaly;
Do[
  d=If[i<num,phi[[i+1]],ref]; ren=If[i<num,zz[[i+1]],1.];
  bare=fn[i]; dressed=bare ren;
  dn=1/(dressed^2+eps^2+(form d)^2);
  anomaly[[i+1]]=Total[measure form^2 d dn];
  normal[[i+1]]=Total[measure form^2 dressed dn];
  If[i<num,
     dr=1/(bare^2+ener^2);
     s0+=2temp Total[measure form^2 (d dn-ref dr)];
     density-=4temp Total[measure eps(dn-dr)]];
 ,{i,0,3num-1}];
{calK,calW}=Transpose[grid[192]];
gd=.025; calE=Sqrt[xi[calK]^2+(w[calK] gd)^2];
g0=1/Total[calK^2 calW/(2Pi^2) w[calK]^2 Tanh[calE/(2temp)]/(2calE)];
(* Keep every small transfer index, followed by a regular subset of larger
   indices, then include the last one for interpolation. *)
mesh=Join[Range[0,16],Range[17,4num-1,4],{4num}];

(* Real trace of two Nambu propagators, using signed frequency labels
   instead of the sign-separated cached matrices in the Rust implementation. *)
ring=Compile[{{m,_Integer},{geom,_Real,2},{pp,_Real,1},{zz0,_Real,1},{d0,_Real},{t0,_Real}},
 Module[{i,j,n=Length[pp],ee1=0.,ee2=0.,f1=0.,f2=0.,x1=0.,x2=0.,d1=0.,d2=0.,
  g1=0.,g2=0.,a=0.,b=0.,gap1=0.,gap2=0.,wn1=0.,wn2=0.,r1=0.,r2=0.,
  z1=1.,z2=1.,p1=0,p2=0,om=0.,coh=0.,corr=0.,raw=0.,refTrace=0.,
  ea=0.,eb=0.,pa=0.,pb=0.,r=0.,v=0.,sg1,sg2,db=0.,term=0.,all=0.},
  om=2.0 Pi t0 m;
  Do[
   x1=geom[[i,1]];g1=geom[[i,2]];x2=geom[[i,3]];g2=geom[[i,4]];
   d1=g1*d0;d2=g2*d0;ee1=Sqrt[x1*x1+d1*d1];ee2=Sqrt[x2*x2+d2*d2];
   coh=(x1*x2+d1*d2)/(ee1*ee2);
   raw=0.;
   Do[
    ea=sg1*ee1;eb=sg2*ee2;
    r=If[Abs[ea]/t0>700,0.,Exp[-Abs[ea]/t0]];pa=If[ea>=0,r/(1+r),1/(1+r)];
    v=If[Abs[eb]/t0>700,0.,Exp[-Abs[eb]/t0]];pb=If[eb>=0,v/(1+v),1/(1+v)];
    db=eb-ea;
    term=If[m==0 && Abs[db]<1.0*^-10,pa*(1-pa)/t0,(pa-pb)*db/(db*db+om*om)];
    raw+=0.5*(1+sg1*sg2*coh)*term,
   {sg1,-1,1,2},{sg2,-1,1,2}];
   corr=0.;
   Do[
    p1=If[j+m<0,-j-m-1,j+m];p2=If[j<0,-j-1,j];
    If[p1<n || p2<n,
     wn1=(2(j+m)+1)*Pi*t0;wn2=(2j+1)*Pi*t0;
     gap1=If[p1<n,pp[[p1+1]]*g1,d1];gap2=If[p2<n,pp[[p2+1]]*g2,d2];
     z1=If[p1<n,zz0[[p1+1]],1.]; z2=If[p2<n,zz0[[p2+1]],1.];
     r1=wn1*z1;r2=wn2*z2;
     a=2*(-r1*r2+x1*x2+gap1*gap2)/((r1*r1+x1*x1+gap1*gap1)*(r2*r2+x2*x2+gap2*gap2));
     refTrace=2*(-wn1*wn2+x1*x2+d1*d2)/((wn1*wn1+ee1*ee1)*(wn2*wn2+ee2*ee2));
     corr+=a-refTrace
    ],
   {j,-n-m,n-1}];
   all+=geom[[i,5]]*(-raw+t0*corr),
  {i,Length[geom]}];
 all],RuntimeOptions->"Speed"];

(* Each row contains energies and form factors at the two shifted momenta.
   The transverse current weight includes the azimuthal average. *)
angular= (Range[12]-1/2)/12;
response[q_?NumericQ] := Module[{geom,rc,pk,inv,c,v,d,wq},
 geom=Flatten[Table[
   With[{kp=Sqrt[ks[[i]]^2+q^2/4+ks[[i]] q u],km=Sqrt[ks[[i]]^2+q^2/4-ks[[i]] q u]},
    {xi[kp],w[kp],xi[km],w[km],measure[[i]] ks[[i]]^2 (1-u^2)/(2mass^2 Length[angular])}],
   {i,Length[ks]},{u,angular}],1];
 rc=Interpolation[Transpose[{mesh, density/mass+(ring[#,geom,phi,zz,ref,temp]& /@ mesh)}],
      InterpolationOrder->1];
 pk=rc /@ Range[0,4num];
 inv=(q^2+(bn[Range[0,4num]]/4)^2)/(4Pi .15);
 c=.7/(1+(bn[Range[0,4num]]/.15)^2);
 v=1/(1+c pk); d=1/(inv+v pk); wq=1/(1/(1/inv+c)+pk);
 {pk,d,v,wq}];
control=response[.8];
projection=(Range[6]-1/2)/6;
weights=8 projection^3 (1-projection^4);weights=weights/Total[weights];
ex=weights.(Last[response[2kf #^2]]& /@ projection);
(* Combine positive and reflected frequencies before evaluating the
   anomalous and normal right-hand sides. The residual compares the
   recomputed map with the archived state. *)
deltaNext=Table[g0 s0-strength temp Sum[
    (ex[[Abs[i-j]+1]]+ex[[i+j+2]])anomaly[[j+1]],{j,0,3num-1}],{i,0,num-1}];
zNext=Table[1+strength temp/fn[i] Sum[
    (ex[[Abs[i-j]+1]]-ex[[i+j+2]])normal[[j+1]],{j,0,3num-1}],{i,0,num-1}];
residual=Max[Abs[Join[deltaNext-phi,zNext-zz,{g0 s0-ref}]]];
Print["DS-B75/DS-B76 residual=",residual," density=",density," g0=",g0,
 " low_gap=",First[phi]/First[zz]," K0=",control[[1,1]]," D0=",control[[2,1]]," v0=",control[[3,1]]," Wbar0=",First[ex]];
If[residual>6 10^-9 || Abs[control[[2,1]]-tab[[1,9]]]>2 10^-8,Exit[2]];

(* Exact projected photon/auxiliary covariance and Maxwell-field vertex. *)
block={{h+k,k},{k,k+1/c}};
inv=Inverse[block];
factor=1/(1+c k);
screen=1/(h+k factor);
checks=Together /@ {inv[[1,1]]-screen,(inv[[1,1]]+inv[[2,1]])/inv[[1,1]]-factor,
  Total[Flatten[inv]]-factor^2 screen-c factor,
  D[screen,k]+screen^2 factor^2,D[factor,k]+c factor^2};
Print["DS-B76 two_field_residuals=",checks];
If[checks=!={0,0,0,0,0},Exit[3]];
Exit[0];
