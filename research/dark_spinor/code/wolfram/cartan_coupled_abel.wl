(* Exact Cartan restriction and independent Abel / spacing tests. *)
ClearAll["Global`*"];
f=DiagonalMatrix[{x,x,y,y}];
potential=Expand[2 af (Tr[f]^2-Tr[f.f])+24 Det[f]];
target=4 af (x^2+y^2)+16 af x y+24 x^2 y^2;
If[Expand[potential-target]=!=0,Exit[1]];
c=4 af+24 x^2;
square=c (y+8 af x/c)^2+4 af x^2-64 af^2 x^2/c;
If[Together[potential-square]=!=0,Exit[2]];
transform=FullSimplify[(4 af x^2-64 af^2 x^2/c)/.x->Sqrt[af/6]Sinh[t],af>0&&Element[t,Reals]];
If[FullSimplify[transform-(2 af^2/3)(Sinh[t]^2-4Tanh[t]^2),af>0&&Element[t,Reals]]=!=0,Exit[3]];
Print["DS-G99t potential=",potential," square_completed=True"," real_transform=",transform];

j[z_?NumericQ] := Exp[-9 I z/2] BesselK[0,-I z/2]+
  2 NIntegrate[Exp[I z Sinh[t]^2] (Exp[-4 I z Tanh[t]^2]-Exp[-4 I z]),{t,0,2,4,6},
       WorkingPrecision->27,AccuracyGoal->11,PrecisionGoal->11,MaxRecursion->24];
a=1/8; v=1; al=a^4 v; z=2 al/3;
jj=j[z];
tail=8 z (1-Tanh[6]);
ratio=Abs[j[2 a^4 (3/4)/3]]/Abs[jj] (3/4)^(-3/2);
Print["DS-G99t J_at_a_1_over_8=",N[jj,14]," tail_bound=",N[tail,9]," volume_ratio_v075=",N[ratio,12]];
If[Abs[jj-(9.533457545473+1.565116148757 I)] > 2 10^-8,Exit[4]];
(* Finite positive damping uses the exact y Gaussian before x is integrated. *)
abel[d_?NumericQ] := Sqrt[Pi] NIntegrate[
    Exp[(-d+4 I al) x^2-64al^2 x^2/(d-I al(4+24x^2))]/Sqrt[d-I al (4+24x^2)],
    {x,-Infinity,0,Infinity},WorkingPrecision->27,AccuracyGoal->9,PrecisionGoal->9,MaxRecursion->30];
a=1/2; al=a^4;
limit=Exp[I Pi/4] Sqrt[Pi/(24 al)] j[2 al/3];
(* Reuse the same positive damping on the two original variables.
   Moderate epsilons keep the directly integrated x tail well-conditioned. *)
damp={1/10,1/25,1/80};
deltas=Abs[(abel /@ damp)-limit];
Print["DS-G99t co_damped_Abel_errors=",N[deltas,9]];
If[!And@@Thread[Differences[deltas]<0],Exit[5]];
z=1/10^9;
small=j[z]+Log[z/4]+EulerGamma-I Pi/2;
Print["DS-G99u leading_small_z_residual=",N[small,8],
 " volume_limit_v075=",N[(3/4)^(-3/2),13]," volume_limit_v125=",N[(5/4)^(-3/2),13]];
If[Abs[small]>10^-6,Exit[6]];
(* Large L approximation to the logarithmic factor, with the same
   finite reference constants retained. The modulus squared gives a real log. *)
xx=L+Log[6]-EulerGamma;
logRatio=Log[((xx-Log[vv])^2+(Pi/2)^2)/(xx^2+(Pi/2)^2)]/2;
coefficient=FullSimplify[Limit[L logRatio,L->Infinity,Assumptions->vv>0],vv>0];
Print["DS-G99u product_after_v_power_coefficient=",coefficient];
If[coefficient=!=-Log[vv],Exit[7]];
Exit[0];
