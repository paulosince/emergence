"""Visualização de um caso S94. Os estados extremos são calculados exatamente.
Interpolação artística entre estados; não é trajetória de crescimento simulada."""
from ensaio import *
from PIL import Image,ImageDraw,ImageFont
from math import sin,cos,pi,sqrt
import subprocess
import imageio_ffmpeg
from pathlib import Path
def faces_for(i,sites,L,R):
    p=sites[i];faces=box(R);neighbors=[]
    for j,q in enumerate(sites):
        raw=sub(q,p)
        for d in product(*[[v+k*L for k in (-1,0,1) if abs(v+k*L)<=2*R] for v in raw]):
            d2=dot(d,d)
            if 0<d2<=(2*R)**2:neighbors.append((d2,d,(j,tuple((d[k]-raw[k])//L for k in range(3)))))
    for ds,d,own in sorted(neighbors):faces=clip(faces,tuple(2*x for x in d),ds,own)
    assert all(own is not None for own,_,_ in faces)
    return faces
def plus(a,b):return tuple(x+y for x,y in zip(a,b))
def mul(a,s):return tuple(x*s for x in a)
def centroid(p):return tuple(sum(x[k] for x in p)/len(p) for k in range(3))
def dist2(a,b):return dot(sub(a,b),sub(a,b))
def lineplane(a,b,n,h):return plus(a,mul(sub(b,a),(h-dot(n,a))/dot(n,sub(b,a))))
def inpoly(p,poly,n):
    vals=[dot(xyzcross(sub(poly[(k+1)%len(poly)],v),sub(p,v)),n) for k,v in enumerate(poly)]
    return all(x>0 for x in vals) or all(x<0 for x in vals)
def margin(p,poly):
    n=xyzcross(sub(poly[1],poly[0]),sub(poly[2],poly[0]))
    return dot(n,sub(p,poly[0]))**2/dot(n,n)
a=42*UM;jit=500000;L=3*a;r=Random(1701)
sites=sorted(tuple(v[k]*a+b[k] for k in range(3)) for v in product(range(3),repeat=3) for b in [(0,0,0),(a//2,)*3])
sites=[tuple((x+r.randint(-jit,jit))%L for x in p) for p in sites]
R=ceildiv(ceil_sqrt(5*a*a),4)+ceil_sqrt(3*jit*jit)+1
selected=None
for i in sorted(range(len(sites)),key=lambda k:dist2(sites[k],(L//2,)*3)):
    af=faces_for(i,sites,L,R);assert len(af)==14
    for idx,(own,n,Fo) in enumerate(af):
        if len(Fo)!=4:continue
        j,shift=own;B=tuple(sites[j][k]+shift[k]*L-sites[i][k] for k in range(3));g=centroid(Fo);t=F(1,4)
        C=tuple(F(round(x*(1+t)/2)) for x in g);inner=[mul(v,t) for v in Fo];h=dot(n,Fo[0])
        cr=ceil_sqrt_frac(max(dist2(v,C) for v in Fo+inner))
        cf=[Fo,inner]+[[Fo[k],Fo[(k+1)%len(Fo)],inner[(k+1)%len(Fo)],inner[k]] for k in range(len(Fo))]
        p=lineplane((0,0,0),C,n,t*h);q=lineplane(B,C,n,h)
        lengths=[ceil_sqrt_frac(dist2(x,y)) for x,y in [(p,(0,0,0)),(p,C),(q,C),(q,B)]]
        if min(lengths)<=4*UM or cr>25*UM or any(margin(C,f)<(4*UM)**2 for f in cf):continue
        if not inpoly(p,inner,n) or not inpoly(q,Fo,n):continue
        bf=faces_for(j,sites,L,R);selected=(i,j,idx,af,bf,Fo,n,B,C,p,q,t,lengths,cr);break
    if selected:break
assert selected,"Nenhum exemplo visual com soma no interior"
i,j,idx,AF,BF,Fo,n,B,C,P,Q,T,lengths,cr=selected
geom={"seed":1701,"step_pm":a,"jitter_pm":jit,"A":i,"B":j,"C_relative_pm":[int(x) for x in C],"B_relative_pm":B,"radial_lengths_pm":lengths,"C_reach_pm":cr,"case_depth":str(T),"face_vertices_pm":[[str(x) for x in p] for p in Fo],"note":"geométrico, não passa min 10 µm; soma C cabe no frusto"}
print("VIDEO_GEOMETRY",json.dumps(geom),flush=True)
out=Path("ustr-video");out.mkdir(exist_ok=True)
(out/"geometria.json").write_text(json.dumps(geom,indent=2),encoding="utf8")
# Rendering floats are solely visual projections of certified coordinates.
A=(0.,0.,0.);Bb=tuple(x/UM for x in B);Cc=tuple(float(x)/UM for x in C)
af=[[tuple(float(x)/UM for x in p) for p in poly] for _,_,poly in AF]
bf=[[tuple(float(x+B[k])/UM for k,x in enumerate(p)) for p in poly] for _,_,poly in BF]
face=[tuple(float(x)/UM for x in v) for v in Fo]
Pp=tuple(float(x)/UM for x in P);Qq=tuple(float(x)/UM for x in Q)
M=mul(Bb,.5)
Z=(0.,0.,1.);D=mul(Bb,1/sqrt(dot(Bb,Bb)))
if abs(dot(D,Z))>.9:Z=(0.,1.,0.)
UP=xyzcross(D,Z);UP=mul(UP,1/sqrt(dot(UP,UP)));V=xyzcross(UP,D)
# Keep A–B axis predominantly horizontal but show shared face.
W,H=1120,800;S=2;WW,HH=W*S,H*S
fontdir="/usr/share/fonts/truetype/dejavu/"
def font(size,bold=False):
    try:return ImageFont.truetype(fontdir+("DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"),int(size*S))
    except OSError:return ImageFont.load_default(size=int(size*S))
f16=font(16);f22=font(22);f28=font(28,True);f34=font(34,True)
teal=(52,210,195);blue=(100,154,245);gold=(255,179,72);white=(224,239,252)
def paint(frame):
    sec=frame/24;angle=.55+.23*sin(sec*.38);elev=.30
    right=plus(mul(D,cos(angle)),mul(V,sin(angle)));forward=plus(mul(D,-sin(angle)),mul(V,cos(angle)))
    vertical=plus(mul(UP,cos(elev)),mul(forward,sin(elev)));depth=plus(mul(forward,cos(elev)),mul(UP,-sin(elev)))
    def view(p):
        p=sub(p,M);return ((W*.50+dot(p,right)*9.0)*S,(H*.48-dot(p,vertical)*9.0)*S,dot(p,depth))
    bg=Image.new("RGB",(WW,HH),(8,17,30));im=bg.convert("RGBA")
    dr=ImageDraw.Draw(im)
    dr.text((30*S,26*S),"EMERGENCE  /  V21",font=f16,fill=(112,153,180))
    dr.text((30*S,55*S),"Ustr · deformação direcional",font=f34,fill=white)
    # Smooth illustration of a frustum growing toward A from the shared face.
    z=max(0.,min(1.,(sec-2.5)/5));z=z*z*(3-2*z);t=1-(1-float(T))*z
    items=[]
    def polygon(poly,col,alpha,width=1.1):
        pp=[view(x) for x in poly]
        items.append((sum(x[2] for x in pp)/len(pp),"poly",pp,col,alpha,width))
    def line(a,b,col,width=3):
        pp=[view(a),view(b)];items.append((sum(x[2] for x in pp)/2,"line",pp,col,255,width))
    def ball(p,c,col,r=4):
        q=view(p);items.append((q[2],"ball",[q],col,255,r))
    for k,f in enumerate(af):
        if k!=idx or z==0:polygon(f,teal,27)
    for f in bf:polygon(f,blue,25)
    if z:
        inn=[mul(p,t) for p in face]
        polygon(inn,gold,66,1.8);polygon(face,gold,55,1.8)
        for k in range(len(face)):
            u=(k+1)%len(face);polygon([face[k],face[u],inn[u],inn[k]],gold,67,1.6)
    if z==0:line(A,Bb,(141,236,226),4)
    elif z>.97:
        line(A,Pp,teal,4);line(Pp,Cc,gold,4);line(Cc,Qq,gold,4);line(Qq,Bb,blue,4);ball(Pp,"",white,0.25);ball(Qq,"",white,0.25)
    ball(A,"A",teal);ball(Bb,"B",blue)
    if z>.97:ball(Cc,"C",gold)
    for dep,kind,pp,col,alpha,sw in sorted(items,key=lambda x:x[0]):
        layer=Image.new("RGBA",im.size);d=ImageDraw.Draw(layer)
        if kind=="poly":
            xy=[(p[0],p[1]) for p in pp];d.polygon(xy,fill=(*col,alpha));d.line(xy+[xy[0]],fill=(*col,180),width=max(1,int(sw*S)))
        elif kind=="line":d.line([(p[0],p[1]) for p in pp],fill=(*col,240),width=int(sw*S))
        else:
            x,y,_=pp[0];rad=sw*9*S
            d.ellipse((x-rad,y-rad,x+rad,y+rad),fill=(*col,245),outline=(238,248,255,255),width=2*S)
            if sw>=4:
                lab="A" if col==teal else "B" if col==blue else "C"
                d.text((x,y),lab,font=f28,fill=(6,17,30),anchor="mm")
        im=Image.alpha_composite(im,layer)
    dr=ImageDraw.Draw(im)
    title="01  •  FRONTEIRA ORIGINAL" if sec<2.5 else ("02  •  DEFORMAÇÃO DO SETOR" if sec<7.5 else "03  •  INTERMEDIAÇÃO A — C — B")
    desc="A e B compartilham uma face." if sec<2.5 else ("O volume dourado é transferido de A para C, sem deslocar A ou B." if sec<7.5 else "C fecha o volume entre A e B; as demais faces permanecem.")
    dr.rounded_rectangle((30*S,650*S,(W-30)*S,775*S),radius=15*S,fill=(13,28,45,245),outline=(40,68,91),width=S)
    dr.text((47*S,664*S),title,font=f22,fill=gold if sec>=2.5 else teal)
    dr.text((47*S,696*S),desc,font=f16,fill=white)
    dr.text((47*S,735*S),"Estados geométricos certificados · transição ilustrativa · não é dinâmica do motor",font=f16,fill=(146,177,200))
    return im.convert("RGB").resize((W,H),Image.Resampling.LANCZOS)
ffmpeg=imageio_ffmpeg.get_ffmpeg_exe()
cmd=[ffmpeg,"-y","-hide_banner","-loglevel","error","-f","rawvideo","-pix_fmt","rgb24","-s",f"{W}x{H}","-r","24","-i","-","-an","-c:v","libx264","-crf","20","-pix_fmt","yuv420p","-movflags","+faststart",str(out/"USTR-deformacao-direcional.mp4")]
proc=subprocess.Popen(cmd,stdin=subprocess.PIPE)
for f in range(240):
    im=paint(f)
    if f in (0,100,235):im.save(out/f"quadro-{f:03d}.png")
    proc.stdin.write(im.tobytes())
proc.stdin.close();assert proc.wait()==0
subprocess.run([ffmpeg,"-v","error","-i",str(out/"USTR-deformacao-direcional.mp4"),"-f","null","-"],check=True)
print("VIDEO_OK",json.dumps({"frames":240,"fps":24,"duration_s":10,"width":W,"height":H,"bytes":(out/"USTR-deformacao-direcional.mp4").stat().st_size}),flush=True)
