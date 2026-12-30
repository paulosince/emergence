#!/usr/bin/env python3
"""S159: permutar rótulos de faixas por trocas adjacentes no feixe,
sem sobrepor linhas no plano transversal por construção. A separação
tridimensional dos envelopes, inclusive do fan, é verificada à parte.
Usa apenas geometria estática, sem sinais, incidências ou descargas."""
import json,struct,sys,pathlib,hashlib
from fractions import Fraction
from collections import deque
root=pathlib.Path(__file__).resolve().parents[3]
h=root/"oficial-rust/ensaios/transducao-v18-rust/hardware"
d=pathlib.Path(sys.argv[1])
old=json.loads((d/"vias-visuais.json").read_text())
m=json.loads((h/"geometria-ril-manifesto.json").read_text())["nucleos"]
raw=(h/"slots-historicos-ril.bin").read_bytes()
assert raw[:8]==b"V21PHT01" and len(raw)==8+2*64*25
b,c=m["semieixos_pm"][1:]
P=10**9
pitch=105_000_000
def pm(x):return round(Fraction.from_float(x)*P)
def xyz(q):r,u,p=q;return (-pm(p),-pm(r),pm(u))
def dist2(a,b):return sum((x-y)**2 for x,y in zip(a,b))
def lerp(a,b,num,den):return a+round(Fraction((b-a)*num,den))
blob=bytearray(b"V21GUI01")
reports=[]
for ear in (0,1):
    orig=[ [xyz(q) for q in o["points"]] for o in sorted(old["vias"][ear],key=lambda o:o["band"]) ]
    slots=list(struct.iter_unpack("<Bqqq",raw[8+ear*64*25:8+(ear+1)*64*25]))
    assert all(orig[s[0]][-1]==s[1:] for s in slots)
    cen=m["centros_pm"][ear];sg=1 if ear==0 else -1
    slots.sort(key=lambda s:((s[3]-cen[2])*b-sg*(s[2]-cen[1])*c,*s[1:]))
    desired=[s[0] for s in slots] # slot inicial que cada banda precisa alcançar
    cross=[(p[14][0],p[14][2]) for p in orig]
    final_cross=[(p[-1][0],p[-1][2]) for p in orig]
    y0=orig[0][14][1];y1=orig[0][-1][1]
    assert all(p[14][1]==y0 and p[-1][1]==y1 for p in orig)
    assert abs(y1-y0)>1_000_000_000
    # Vizinhos da malha triangular histórica. Coordenadas inteiras
    # arredondadas independentemente: diferença de cada componente <=1pm
    # em relação à diferença geométrica. A margem de 2pm certifica
    # apenas a identificação de adjacentes, não a ocupação.
    adj=[sorted(j for j in range(64) if i!=j and (pitch-2)**2<=dist2(cross[i],cross[j])<=(pitch+2)**2) for i in range(64)]
    assert all(2<=len(a)<=6 for a in adj)
    root_slot=min(range(64),key=lambda i:(sum(dist2(cross[i],p) for p in cross),i))
    tree=[set() for _ in cross];seen={root_slot};q=deque([root_slot])
    while q:
        k=q.popleft()
        for j in adj[k]:
            if j not in seen:
                tree[k].add(j);tree[j].add(k);seen.add(j);q.append(j)
    assert len(seen)==64
    # Fixar sucessivamente folhas da árvore restante. Caminho único
    # leva à folha o rótulo que lhe pertence. Nunca altera folha fixada.
    occ=list(range(64));where=list(range(64));wanted=[desired.index(i) for i in range(64)]
    active=set(range(64));swaps=[]
    while len(active)>1:
        leaf=min(i for i in active if i!=root_slot and len(tree[i]&active)==1)
        src=where[wanted[leaf]]
        assert src in active
        prev={src:None};q=deque([src])
        while leaf not in prev:
            k=q.popleft()
            for j in sorted(tree[k]&active):
                if j not in prev:prev[j]=k;q.append(j)
        route=[leaf]
        while route[-1]!=src:route.append(prev[route[-1]])
        route.reverse()
        for i,j in zip(route,route[1:]):
            swaps.append((i,j))
            a,b_=occ[i],occ[j];occ[i],occ[j]=b_,a;where[a],where[b_]=j,i
        assert occ[leaf]==wanted[leaf];active.remove(leaf)
    assert where==desired
    # Agrupar trocas cujo suporte é independente. Trocas nas mesmas
    # posições respeitam a ordem original; vizinhas demais não
    # compartilham etapa. Distância é regra geométrica, não calibração
    # para produzir uma representação.
    stages=[];last=[-1]*64
    for i,j in swaps:
        k=max(last[i],last[j])+1
        while k<len(stages) and any(min(dist2(cross[a],cross[b_]) for a in (i,j) for b_ in uv)<(2*pitch)**2 for uv in stages[k]):k+=1
        while len(stages)<=k:stages.append([])
        stages[k].append((i,j));last[i]=last[j]=k
    n=len(stages)+1
    # Transladar/dilatar a seção ao longo do percurso inteiro em vez
    # de forçar a mudança de eixo e a expansão no último intervalo.
    def at(slot,t,den):return tuple(lerp(a,b,t,den) for a,b in zip(cross[slot],final_cross[slot]))
    lines=[p[:15].copy() for p in orig]
    occ=list(range(64))
    for k,stage in enumerate(stages):
        mid={};after=list(occ)
        for i,j in stage:
            x,z=at(i,2*k+1,2*n);X,Z=at(j,2*k+1,2*n)
            # Rotação discreta de 180 graus por dois segmentos.
            # Meio do percurso: deslocamentos perpendiculares opostos.
            mid[i]=(round(Fraction(x+X-(Z-z),2)),round(Fraction(z+Z+(X-x),2)))
            mid[j]=(round(Fraction(x+X+(Z-z),2)),round(Fraction(z+Z-(X-x),2)))
            after[i],after[j]=after[j],after[i]
        ym=lerp(y0,y1,2*k+1,2*n);ye=lerp(y0,y1,k+1,n)
        for slot,band in enumerate(occ):
            x,z=mid.get(slot,at(slot,2*k+1,2*n));lines[band].append((x,ym,z))
        occ=after
        for slot,band in enumerate(occ):
            x,z=at(slot,k+1,n);lines[band].append((x,ye,z))
    assert occ==wanted
    for band,line in enumerate(lines):
        fim=slots[band][1:]
        line.append(fim)
        assert all(a!=b for a,b in zip(line,line[1:])) and line[:15]==orig[band][:15]
        blob.extend(struct.pack("<BBI",ear,band,len(line)))
        for p in line:blob.extend(struct.pack("<qqq",*p))
    report=dict(ear=ear,trocas=len(swaps),etapas=len(stages),pontos=len(lines[0]),longitudinal_pm=abs(y1-y0),vizinhos=[min(map(len,adj)),max(map(len,adj))])
    reports.append(report);print("S159",report,flush=True)
(d/"corredores-permutados-gradual.bin").write_bytes(blob)
(d/"permutacao-gradual-manifesto.json").write_text(json.dumps(dict(schema="V21GUI01",sha256=hashlib.sha256(blob).hexdigest(),fonte_slots=hashlib.sha256(raw).hexdigest(),auditorias=reports,status="candidato estático; separar envelopes e fan individual antes de crescimento"),indent=2)+"\n")
