"""BWV 565 — candidato v3, nove ataques, fonte pública de 1867.
Interpretação própria, não gravação de terceiros. Não executa V18.
"""
import array, hashlib, json, math, pathlib, sys, wave
from math import sin, cos, pi, exp
folder=pathlib.Path(__file__).resolve().parent
SR=48000
# Ornamento flexível, longa sustentação e pausa expressiva; descida acelera
# suavemente e freia antes da resolução. Sem glissando entre tubos.
eventos=[
 ("A",81,0.000,0.145), ("G",79,0.152,0.097), ("A",81,0.252,1.460),
 ("G",79,2.200,0.091), ("F",77,2.294,0.079), ("E",76,2.376,0.073),
 ("D",74,2.452,0.074), ("C#",73,2.529,0.083), ("D",74,2.615,1.032)
]
duration=6.35
n=round(duration*SR)
L=array.array("d",[0.0])*n
R=array.array("d",[0.0])*n
def bez(x):
    x=max(0.,min(1.,x)); return x*x*(3.-2.*x)
# Registro pleno: principal, flauta, oitava, quinta, mistura, palheta leve.
# Cada rank tem harmônicos, ataque, soltura, posição, e afinação mínima.
ranks=[
 (1,1., (1.,.22,.12,.065,.04,.02), .027,.075,-.22,0.0),
 (1,.32,(1.,.08,.065,.02), .041,.095,.24,-.65),
 (2,.40,(1.,.22,.10,.04), .018,.067,.12,.32),
 (3,.13,(1.,.25,.09), .015,.055,-.30,.25),
 (4,.14,(1.,.22,.12), .011,.052,.32,-.23),
 (1,.26,(1.,.58,.38,.27,.17,.13,.09,.06,.04), .052,.10,.05,.5)
]
for j,(name,midi,start,hold) in enumerate(eventos):
    offset=round(start*SR)
    for pitch,voice in ((midi,.69),(midi-12,1.0)):
        base=440*2**((pitch-69)/12)
        for rid,(ratio,weight,harm,attack,release,pan,cents) in enumerate(ranks):
            f=base*ratio*2**(cents/1200)
            hs=[(k,a) for k,a in enumerate(harm,1) if k*f<SR/2]
            amp=weight*voice
            lp=math.sqrt((1-pan)/2); rp=math.sqrt((1+pan)/2)
            # Pequena variação de ataque de tubos (não alteração de altura).
            for i in range(round((hold+release)*SR)):
                t=i/SR
                idx=offset+i
                if idx>=n: break
                onset = bez(t/attack)
                off = 1. if t<hold else 1.-bez((t-hold)/release)
                env=onset*off
                airy=.07*exp(-t/.065)
                tone=sum(a*(1.+airy*(k-1))*sin(2*pi*k*f*t+.26*k*k+.41*rid) for k,a in hs)
                v=tone*amp*env
                L[idx]+=lp*v; R[idx]+=rp*v
# Arquivo seco estéreo preservado separadamente para decidir o protocolo
# de transdução depois. Não simular reverberação duas vezes na V18.
def save(name,left,right,scale):
    p=folder/name
    pcm=array.array("h")
    for a,b in zip(left,right):
        pcm.append(round(a*scale*32767)); pcm.append(round(b*scale*32767))
    if sys.byteorder!="little": pcm.byteswap()
    with wave.open(str(p),"wb") as w:
        w.setnchannels(2); w.setsampwidth(2); w.setframerate(SR); w.writeframes(pcm.tobytes())
    with wave.open(str(p),"rb") as w:
        assert w.getnchannels()==2 and w.getframerate()==SR and w.getnframes()==n
    return hashlib.sha256(p.read_bytes()).hexdigest()
# Primeiras reflexões espacializadas e uma cauda difusa de recinto.
mid=array.array("d",((a+b)*.5 for a,b in zip(L,R)))
def room(direct,other,delays,early):
    out=array.array("d",(a*.78+b*.035 for a,b in zip(direct,other)))
    for ms,g in early:
        d=round(ms*SR/1000)
        for i in range(d,n): out[i]+=g*mid[i-d]
    wet=array.array("d",[0.0])*n
    for ms in delays:
        d=round(ms*SR/1000)
        fb=10**(-3*(d/SR)/2.25)
        buf=array.array("d",[0.0])*d
        state=0.; pos=0
        for i in range(n):
            old=buf[pos]; state=.27*state+.73*old
            buf[pos]=mid[i]+fb*state
            wet[i]+=old*.058
            pos+=1
            if pos==d: pos=0
    for i in range(n):
        # Últimos 350 ms encerram ressonância restante sem clique.
        fade=1.-bez((i/SR-(duration-.35))/.35)
        out[i]=(out[i]+wet[i])*fade
    return out
WL=room(L,R,[31.7,37.9,43.3,59.1],[(19,.15),(38,.10),(71,.065),(109,.04)])
WR=room(R,L,[34.3,41.1,47.9,61.7],[(24,.14),(46,.09),(84,.06),(123,.04)])
p=max(max(map(abs,WL)),max(map(abs,WR)),max(map(abs,L)),max(map(abs,R)))
scale=.91/p
hashwet=save("bwv565-9-notas-v3-estereo.wav",WL,WR,scale)
hashdry=save("bwv565-9-notas-v3-seco.wav",L,R,scale)
assert len(eventos)==9 and sum(abs(a-b) for a,b in zip(WL,WR))>0
assert max(abs(WL[-1]),abs(WR[-1]))<1e-5
meta={
 "status":"candidato v3 para aprovação auditiva; nenhuma incidência gerada",
 "fonte":"J. S. Bach, BWV 565, Bach-Gesellschaft-Ausgabe XV, Wilhelm Rust, 1867, p. 267",
 "partitura":"https://www.mutopiaproject.org/cgibin/piece-info.cgi?id=1780",
 "render":"órgão aditivo de seis registros; rubato e envelopes cúbicos; cauda estéreo sintética; original seco separado",
 "sample_rate_hz":SR,"canais":2,"pcm_bits":16,"duration_s":duration,"referencia_hz":440,
 "eventos":[{"ordem":j+1,"nota":nome,"midi_superior":midi,"midi_inferior":midi-12,"inicio_s":ini,"duracao_s":hold} for j,(nome,midi,ini,hold) in enumerate(eventos)],
 "sha256":{"estereo":hashwet,"seco":hashdry},
 "reverb_rt60_nominal_s":2.25,"normalizacao_compartilhada":scale,
 "rms_diferenca_estereo":math.sqrt(sum((a-b)**2 for a,b in zip(WL,WR))/n)*scale
}
(folder/"estimulo-v3.json").write_text(json.dumps(meta,ensure_ascii=False,indent=2)+"\n",encoding="utf-8")
print(json.dumps(meta,ensure_ascii=False))
