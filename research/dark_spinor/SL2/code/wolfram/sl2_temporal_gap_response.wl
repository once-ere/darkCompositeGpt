(* DS-B97. Independently integrate the frequency-dependent patch with
   adaptive quadrature. Check the Ward algebra and the constant-gap limit. *)
identity=IdentityMatrix[2];
tau1={{0,1},{1,0}};
tau3={{1,0},{0,-1}};
bareInverse[nu_,xi_,g_] := I nu identity-xi tau3-g tau1;
vertex0=identity+I (gplus-gminus)/eta tau1;
difference=I eta vertex0-2 delta tau3-
  (bareInverse[nu+eta/2,xi+delta,gplus]-bareInverse[nu-eta/2,xi-delta,gminus]);
If[!TrueQ[frequencyFeedbackReplay],
If[Expand[difference] =!= ConstantArray[0,{2,2}],Exit[1]];
Print["Ward contraction verified symbolically"]];
a=3/100;
rolloff=3/50;
velocity=2/3;
normalChi=(8/25) 3/Pi^2;
dia=normalChi velocity^2/3;
gap[n_,shape_] := a (1+shape n^2/(rolloff^2+n^2));
dg[n_,shape_] := 2 a shape n rolloff^2/(rolloff^2+n^2)^2;
(* Use (A B - nu+ nu- - Delta+ Delta-)/(A B) directly at high
   precision, whereas the Rust code uses a norm of a difference. *)
kernel[n_?NumericQ,eta_,d_,shape_] := Module[{p=n+eta/2,m=n-eta/2,ap,am,gp,gm},
  gp=gap[p,shape]; gm=gap[m,shape]; ap=Sqrt[p^2+gp^2]; am=Sqrt[m^2+gm^2];
  If[eta==0,
    (gp-n dg[n,shape])^2/(8 ap^3 (ap^2+d^2)),
    (ap+am) (1-(p m+gp gm)/(ap am))/(2 eta^2 ((ap+am)^2+4 d^2))]];
patch[eta_,d_,shape_] := 2 NIntegrate[kernel[n,eta,d,shape],{n,0,Infinity},
  WorkingPrecision->27,AccuracyGoal->15,PrecisionGoal->15];
reference[eta_,d_] := NIntegrate[(1-y^2)/(4 a^2 (1+(d^2+eta^2/4)(1-y^2)/a^2)),
  {y,0,1},WorkingPrecision->27,AccuracyGoal->15,PrecisionGoal->15];
If[!TrueQ[frequencyFeedbackReplay],
Do[If[Abs[patch[e,d,0]-reference[e,d]]>10^-12,Exit[2]],{e,{0,2/25}},{d,{0,1/5}}]];
response[e_,q_,shape_] := Module[{chi,k,free,f,hh,hh0,sx},
  (* Shifted patch energy is proportional to the positive polar cosine. *)
  sx[x_?NumericQ,n_?NumericQ] := kernel[n,e,velocity q x/2,shape];
  chi=2 normalChi NIntegrate[(velocity q x)^2 sx[x,n],{x,0,1},{n,0,Infinity},
        WorkingPrecision->24,AccuracyGoal->10,PrecisionGoal->10];
  k=If[e==0,0,3 dia e^2 NIntegrate[(1-x^2) sx[x,n],{x,0,1},{n,0,Infinity},
        WorkingPrecision->24,AccuracyGoal->10,PrecisionGoal->10]];
  f=(7/10)/(1+(e/(3/20))^2); free=1/(q^2+e^2)+f;
  {chi,k,1/(q^2+chi),free/(1+free k),1/(1+f k)}];
If[!TrueQ[frequencyFeedbackReplay],
If[response[0,2/5,1][[2]] =!= 0,Exit[3]];
Print["Columns: eta, chi, K, D00, W_T, Z_T"];
Do[Print[N[Join[{e},response[e,2/5,1]],13]],{e,{0,3/100,9/100,3/10}}]];
