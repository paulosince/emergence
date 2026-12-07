"""Controle instrumental de formação, não campanha V20 nem validação NB.

Os números abaixo são condições provisórias declaradas, não calibradas para
obter ligação. Implementa observação de início, crescimento, pico local e
constituição. Não implementa o ensaio independente de aceite/Tiamat.
"""
from collections import deque
from dataclasses import dataclass, asdict
from pathlib import Path
import argparse, hashlib, json
import numpy as np
from scipy.spatial.distance import cdist
from episodios_ustr import EpisodiosUstr
from percorrimento_local import PontaLivre, ExpansaoUstr
from populacao_ustr import sortear

AX = np.vstack((np.eye(3), -np.eye(3)))


@dataclass(frozen=True)
class Provisorio:
    cubo: float = .02            # mm; resolução da geometria de partida
    passo: float = .1            # ms, menor que 1 ms; eventos nativos preservados
    velocidade: float = .3       # mm/ms; valor de referência da bancada histórica
    pulso: float = 20.           # ms; controle instrumental, não janela de seleção
    ganho: float = .02           # mm por incidência unitária; 1 cubo para o controle
    glut: float = .04            # suporte espacial de controle; separado de ITS
    its: float = .06
    alcance_ustr: float = .06    # 3 cubos; território previamente discutido
    contato: float = .02
    limiar_glut: float = .16     # escala do sinal da bancada, não concentração NB
    limiar_its: float = .12
    expiracao_sinal: float = 2.  # ms; suporte temporal de controle
    expansao: float = 20.        # ms; hipótese de engenharia deste controle


def ler_ancoras(arquivo, chaves):
    # A malha geométrica da versão anterior identifica as bandas, mas não
    # localiza aqui o ponto individual: esta aproximação é declarada no log.
    p = Path(arquivo)
    if p.suffix == '.json':
        fontes = json.loads(p.read_text())['centros_mm']
        return {b: np.asarray(fontes[str(b)], dtype=float) for b in chaves}
    data = p.read_bytes()
    n = len(data) // 13
    xyz = np.frombuffer(data, dtype='<f4', count=n*3).reshape(n,3)
    bandas = np.frombuffer(data,dtype='u1',offset=n*12)
    return {b:xyz[bandas==b].astype(float).mean(0) for b in chaves}


def controle(entrada, ancoras, c=Provisorio(), *, atraso=0., total=106500):
    # Regiões separadas na geometria, não no executor: um relógio e um campo.
    # Caixas provisórias de volume real (15,488 mm³), não anatomia validada.
    g=np.indices((121,200,80),dtype=np.int16).reshape(3,-1).T
    faixas=np.array_split(g,11)
    perfil=np.linspace(2.,1.,len(faixas))
    cores=[]; cotas=[]; nucleo=47.4
    for side,seed in [(-1,2020),(1,2021)]:
        q,a=sortear(faixas,perfil,total,semente=seed)
        x,y,z=q.astype(float).T
        cores.append(np.c_[side*(nucleo-x*c.cubo),(y-99.5)*c.cubo,(z-39.5)*c.cubo])
        cotas.append(a.tolist())
    inicial=np.vstack(cores)
    ustr=[*inicial]
    rng=np.random.default_rng(776)
    amostra=inicial[rng.choice(len(inicial),min(len(inicial),400),replace=False)].tolist()
    glut=deque(); its=deque()
    def campo(p, rastros, agora):
        if not len(p) or not rastros:return np.zeros(len(p))
        r=c.glut if rastros is glut else c.its
        q=np.concatenate([p for _,p,_ in rastros])
        m=np.concatenate([a*np.exp(-(agora-t)/c.expiracao_sinal) for t,_,a in rastros])
        return (np.maximum(1-cdist(p,q,'sqeuclidean')/r**2,0)**2)@m
    rede=EpisodiosUstr(inicial,AX,offset=c.alcance_ustr,raio=c.glut,
                    limiar_glut=c.limiar_glut,limiar_its=c.limiar_its,
                    raio_contato=c.contato,campo=campo)
    entradas=[(float(t)+(atraso if side==1 else 0),side,int(b),int(p),float(m))
              for b,p,t,m in entrada for side in (-1,1)]
    entradas.sort()
    fila=deque(entradas)
    upros={}; uints=[]; expansoes=[]; eventos=[]; movimento=[]; cont={}
    hot_ant=np.empty(0,dtype=bool)
    def log(t,tipo,**x):eventos.append(dict(t=round(t,7),tipo=tipo,**x))
    def na_regiao(x):return nucleo-120*c.cubo<=abs(x[0])<=nucleo and abs(x[1])<=1.99 and abs(x[2])<=.79
    fim=(entradas[-1][0] if entradas else 0.)+4*c.pulso
    for i in range(int(np.ceil(fim/c.passo))+1):
        t=i*c.passo
        novas=[]
        for pai,ponta,f in expansoes:
            x,pronta=f.estado(t)
            movimento.append(dict(t=t,tipo='expansao Ustr',pai=pai,ponta=ponta,xyz=x.tolist()))
            if pronta:
                if not rede.ocupado(x,c.cubo):
                    ustr.append(x);rede.adicionar(x)
                    log(t,'criou Ustr',pai=pai,ponta=ponta,xyz=x.tolist())
                else:log(t,'expansao ocupada',pai=pai,ponta=ponta,xyz=x.tolist())
            else:novas.append((pai,ponta,f))
        expansoes=novas
        while fila and fila[0][0]<=t+1e-9:
            ts,side,band,ponto,mag=fila.popleft()
            chave=(side,band,ponto)
            if chave not in upros:
                q=ancoras[band].copy();q[0]=side*abs(q[0])
                # Corredor anatômico de controle, não alvo Uint nem endereço.
                via=[np.array((side*48.,0.,0.)),np.array((side*nucleo,0.,0.))]
                upros[chave]=PontaLivre(q,c.velocidade,c.pulso,c.ganho),deque(via)
                log(ts,'nasceu Upro',via_entrada=chave,xyz=q.tolist())
            upros[chave][0].incidiu_na_origem(ts,mag)
        for resto in (glut,its):
            while resto and t-resto[0][0]>=c.expiracao_sinal:resto.popleft()
        upt=np.asarray(uints,dtype=float).reshape(-1,3)
        pontas=(upt[:,None,:]+c.contato*AX).reshape(-1,3)
        hot=campo(pontas,glut,t)>=c.limiar_glut
        acendeu=hot & ~np.pad(hot_ant,(0,len(hot)-len(hot_ant)))
        hot_ant=hot
        if acendeu.any():its.append((t,pontas[acendeu],np.ones(int(acendeu.sum()))))
        for ep in rede.passo(t,glut,its,pontas,hot):
            if ep.houve_resposta:continue
            eixo=AX[ep.ponta]
            sensor=ustr[ep.corpo]+c.alcance_ustr*eixo
            primeiro=sensor+c.cubo*eixo
            def livre(x):return na_regiao(x) and not rede.ocupado(x,c.cubo) and not any(np.linalg.norm(p-x)<c.cubo for p in uints)
            if livre(primeiro):
                uints.append(primeiro)
                log(t,'criou Uint',pai_ustr=ep.corpo,ponta=ep.ponta,sensor=sensor.tolist(),xyz=primeiro.tolist())
            else:
                segundo=sensor+2*c.cubo*eixo
                if livre(segundo) and all(np.linalg.norm(np.asarray(k.destino)-segundo)>=c.cubo for _,_,k in expansoes):
                    expansoes.append((ep.corpo,ep.ponta,ExpansaoUstr(t,c.expansao,tuple(sensor),tuple(segundo))))
                    log(t,'iniciou expansao',pai_ustr=ep.corpo,ponta=ep.ponta,xyz=sensor.tolist())
        deposits=[]; strengths=[]
        for chave,(p,via) in upros.items():
            for origem,mag in p.chegou_na_ponta(t):
                deposits.append(p.posicao.copy());strengths.append(mag)
                log(t,'chegou a ponta',via_entrada=chave,t_origem=origem,xyz=p.posicao.tolist())
            if via:
                d=via[0]-p.posicao; limite=np.linalg.norm(d)
            else:
                e=np.array((-chave[0],0.,0.))
                busca=p.posicao+c.contato*AX
                g=campo(busca,glut,t);k=campo(busca,its,t)
                d=e+.25*(g[:3]-g[3:])+(k[:3]-k[3:]); limite=float('inf')
            a,b=p.avancar(t,c.passo,d,limite)
            if not np.array_equal(a,b):movimento.append(dict(t=t,ate=t+c.passo,via_entrada=chave,de=a.tolist(),para=b.tolist()))
            if via and np.linalg.norm(via[0]-p.posicao)<1e-8:
                via.popleft()
                if not via:log(t+c.passo,'saiu da coclea',via_entrada=chave,xyz=b.tolist())
        if deposits:glut.append((t,np.asarray(deposits),np.asarray(strengths)))
    return dict(tipo='controle instrumental; sem ensaio de aceite, disparo ou reuso',
                atraso_ms=atraso, parametros_mm_ms=asdict(c), cotas=cotas, sementes=[2020,2021],
                intervalo_audio_ms=[222,1022], ustr_iniciais=len(inicial),
                ustr_amostra=amostra, ustr_finais=len(ustr), eventos=eventos,
                movimentos=movimento, resumo={k:sum(e['tipo']==k for e in eventos) for k in sorted(set(e['tipo'] for e in eventos))})


if __name__=='__main__':
    a=argparse.ArgumentParser()
    a.add_argument('entrada');a.add_argument('ancoras');a.add_argument('saida')
    a.add_argument('--atraso',type=float,default=0.)
    op=a.parse_args()
    nome=Path(op.entrada)
    e=np.load(nome)['events'] if nome.suffix=='.npz' else np.asarray(json.loads(nome.read_text())['events'],dtype=float)
    r=controle(e,ler_ancoras(op.ancoras,{int(x) for x in e[:,0]}),atraso=op.atraso)
    r['hash_entrada_sha256']=hashlib.sha256(Path(op.entrada).read_bytes()).hexdigest()
    r['hash_geometria_sha256']=hashlib.sha256(Path(op.ancoras).read_bytes()).hexdigest()
    Path(op.saida).write_text(json.dumps(r,ensure_ascii=False,separators=(',',':')))
    print(r['resumo'],r['ustr_iniciais'],r['ustr_finais'],len(r['movimentos']),flush=True)
