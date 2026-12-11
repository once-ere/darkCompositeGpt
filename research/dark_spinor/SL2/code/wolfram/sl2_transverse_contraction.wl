(* DS-B81: exact parameter inequalities and 45-digit finite-map defect. *)
(* Set exact rational model parameters for the two-momentum-patch
   approximation. The state coordinates are the anomalous amplitude phi and
   the dimensionless normal coefficient z. *)
t=3/500; lambda=3/2000; q=4/5; xi=9/50; f0=7/10; nu0=3/20;
charge=3/20; speed=4; target=1/40; b=2 Pi t; wm=11/5;
eMin=89/500; eMax=183/1000; lower=23/1000; upper=3/125; also=63/500;
If[!TrueQ[And[
 xi/(101/100)>eMin, Sqrt[xi^2+upper^2]<eMax,
 4 eMin^2>also,4 upper/xi^2<3,upper/xi<67/500,
 N[4 Exp[-eMin/t],40]<10^-12,
 N[1/(1/(4Pi charge/q^2+f0)+193/1000),40]<wm,
 (3(2eMax)+2(2001/1000)(67/500))/100+10^-7<17/1000,
 (2(2001/1000)eMax+4(2eMax))/100+10^-7<23/1000]],Exit[1]];
(* Bound the positive decreasing transfer sum by its first term plus its
   integral. The subsequent row sums use the norm Max[Abs[phi],Abs[z]/5]. *)
sumMax=1/also+Pi/(2b Sqrt[also]);
g0=2 target/Tanh[target/(2t)];
sq=Sech[lower/(2t(101/100))]^2;
p1=g0 sq/(4t)+lambda(wm/lower+wm^2(17/1000)/also)/2;
p2=g0(1+upper sq/(2t))/2+lambda(wm+wm^2(23/1000)/(2also));
z1=lambda(wm 1250+44wm^2(17/1000)sumMax)/Pi;
z2=lambda(wm 22+44wm^2(23/1000)sumMax)/Pi;
rows={p1+5p2,z1/5+z2};
If[!TrueQ[Max[N[rows,40]]<65/100],Exit[2]];

(* Evaluate the finite-frequency map at a rational candidate with 45-digit
   working precision. The positive-index arrays combine the two signs of
   fermion frequency. *)
n=8192;
s={1160036589333/50000000000000,50079795770427/50000000000000};
{phi,z}=N[s,45];
freq=N[b Range[0,n],45];
energy=Sqrt[phi^2+xi^2]/z;
chi=(phi^2-xi^2)/(phi^2+xi^2);
ring=-(1-chi) 2energy Tanh[energy/(2t)]/(freq^2+4energy^2);
ring[[1]]-=(1+chi) Sech[energy/(2t)]^2/(4t);
k=1/4+ring/(100 z^2);
m=(q^2+(freq/speed)^2)/(4Pi charge);
f=f0/(1+(freq/nu0)^2);
w=1/(1/(1/m+f)+k);
om=N[Pi t (2Range[0,n-1]+1),45];
den=(om z)^2+phi^2;
image={g0 Tanh[phi/(2t z)]/(2z)-lambda t ((Most[w]+Rest[w]).(phi/den)),
 1+lambda ((Most[w]-Rest[w]).(om z/den))/Pi};
defect=Max[Abs[(image-{phi,z})/{1,5}]];
(* Bound the omitted exchange tails by inverse powers of the frequency index.
   The fixed-point distance estimate divides the total defect bound by one
   minus the contraction bound. *)
c=(4 Pi charge speed^2+f0 nu0^2)/b^2;
tailPhi=2 lambda t c phi/(3 b^2 z^2 (n-1)^3);
tailZ=lambda c/(Pi b z n^3);
distance=(defect+Max[tailPhi,tailZ/5])/(1-65/100);
Print["DS-B81 row_upper_bounds=",N[rows,12]," finite_defect=",N[defect,12],
 " tail_bounds=",N[{tailPhi,tailZ},12],
 " infinite_state_error_bound=",N[distance,12]];
If[!TrueQ[distance<5 10^-10],Exit[3]];
Exit[0];
