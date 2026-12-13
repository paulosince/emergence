"""Alistamento integral retomável. Não muda Borda, áudio ou relógio de eventos."""
import argparse
import gzip
import hashlib
import json
import os
from pathlib import Path
import sys

import numpy as np
import scipy
from fluxo_binaural import FS, N_FAIXAS
from alistar import SCHEMA

MUTAVEIS = ("acc","last","q","s","iu","tau","gq","gs","gt","ps")
BLOCO = 2*FS
CAP_EVENTOS = 1_200_000
SOURCES = ("calibracao.json","motor.py","cena.py","coclea.py","pontos.py")
sha = lambda data: hashlib.sha256(data).hexdigest()

def gravar_checkpoint(path, n, fingerprint, hist, zi, estado, cont, primeira, mag, vezes):
    tmp=path.with_suffix(".parcial")
    with tmp.open("wb") as out:
        np.savez(out,n=np.array(n),fingerprint=np.array(fingerprint),hist=hist,zi=zi,
                 cont=cont,primeira=primeira,mag=mag,vezes=vezes,**estado)
        out.flush()
        os.fsync(out.fileno())
    tmp.replace(path)

def processar(mic,borda_path,saida,check_dir,*,max_blocos_por_lado=None):
    sys.path.insert(0,str(borda_path.resolve()))
    from pontos import construir
    from motor import Borda
    from cena import nivel_reflexo
    from coclea import CocleaContinua, atenuacao_reflexo
    if mic.dtype!=np.dtype("<f8") or mic.ndim!=2 or mic.shape[0]!=2 or not mic.shape[1] or not np.isfinite(mic).all():
        raise ValueError("Pressões calibradas bilaterais float64 obrigatórias")
    hash_mic=[sha(v.tobytes()) for v in mic]
    hashes={p:sha((borda_path/p).read_bytes()) for p in SOURCES}
    fonte=sha(Path(__file__).read_bytes())
    pontos=construir()
    capacidade=[len(p["limiar_db"]) for p in pontos]
    if len(capacidade)!=N_FAIXAS or sum(capacidade)!=21731:raise ValueError("Capacidade V18 divergente")
    cortes=np.r_[0,np.cumsum(capacidade)]
    total=int(cortes[-1])
    parametros=json.loads((borda_path/"calibracao.json").read_bytes())["parametros"]
    origens,audit=[],[]
    check_dir.mkdir(parents=True,exist_ok=True)
    def canal_em_blocos(lado,canal):
        c=CocleaContinua(); b=Borda(pontos,parametros)
        fp=sha(json.dumps([hash_mic[lado],hashes,capacidade,FS,BLOCO,CAP_EVENTOS,np.__version__,scipy.__version__,fonte],sort_keys=True).encode())
        percurso=check_dir/f"ouvido-{lado}.npz"
        primeira=np.full(total,np.nan); mag=np.zeros(total,np.float32); vezes=np.zeros(total,np.int64)
        n=0
        if percurso.exists():
            with np.load(percurso,allow_pickle=False) as a:
                if a["fingerprint"].item()!=fp:raise ValueError("Checkpoint não pertence a este áudio e versão")
                n=int(a["n"])
                if n<0 or n>len(canal) or (n!=len(canal) and n%BLOCO):raise ValueError("Checkpoint fora da janela")
                c.hist=a["hist"]; c.zi=list(a["zi"]); b.cont=a["cont"]
                primeira,mag,vezes=(a[k] for k in ("primeira","mag","vezes"))
                state={k:a[k] for k in MUTAVEIS}
                for j,p in enumerate(b.P):
                    for k in MUTAVEIS:p[k]=state[k][cortes[j]:cortes[j+1]].copy()
        if n<len(canal):
            reflexo=nivel_reflexo({"local":canal})
            for conta,inicio in enumerate(range(n,len(canal),BLOCO)):
                if max_blocos_por_lado is not None and conta>=max_blocos_por_lado:return None
                fim=min(inicio+BLOCO,len(canal))
                bloco=slice(inicio,fim)
                comando=c.processar(canal[bloco],atenuacao_reflexo(reflexo[bloco]))
                for j,(ts,p,m) in enumerate(b.rodar(comando,inicio/FS,cap=CAP_EVENTOS)):
                    if not len(ts):continue
                    if (np.any(ts<0) or np.any(~np.isfinite(ts)) or np.any(~np.isfinite(m))
                       or np.any(m<0) or np.any(p<0) or np.any(p>=capacidade[j])):
                        raise ValueError(f"Lote inválido: ouvido {lado}, faixa {j}")
                    positivo=m>0
                    if not np.any(positivo):continue
                    inicio_j,fim_j=cortes[j:j+2]
                    p,t,m=p[positivo],ts[positivo],m[positivo]
                    vezes[inicio_j:fim_j]+=np.bincount(p,minlength=capacidade[j])
                    pref=primeira[inicio_j:fim_j]
                    # A janela de propagação pode reordenar emissões de uma
                    # faixa. A primeira é o menor tempo de chegada por chave.
                    minima=np.full(capacidade[j],np.inf)
                    np.minimum.at(minima,p,t)
                    new=np.flatnonzero((t==minima[p])&(np.isnan(pref[p])|(t<pref[p])))
                    unicos,first=np.unique(p[new],return_index=True)
                    pref[unicos]=t[new[first]]
                    mag[inicio_j+unicos]=m[new[first]]
                estado={k:np.concatenate([p[k] for p in b.P]) for k in MUTAVEIS}
                gravar_checkpoint(percurso,fim,fp,c.hist,np.asarray(c.zi),estado,b.cont,primeira,mag,vezes)
                print(f"Ouvido {lado}: {fim}/{len(canal)} amostras, {(vezes>0).sum()} posições",flush=True)
                yield fim
        linhas=[]; por_faixa=[]; totais=[]
        for j in range(N_FAIXAS):
            inicio,fim=cortes[j:j+2]
            ativos=np.flatnonzero(vezes[inicio:fim]>0)
            por_faixa.append(len(ativos)); totais.append(int(vezes[inicio:fim].sum()))
            linhas.extend((j,int(p),float(primeira[inicio+p]),float(mag[inicio+p]),int(vezes[inicio+p])) for p in ativos)
        yield linhas,dict(pontos_ativos_por_faixa=por_faixa,incidencias_por_faixa=totais,
                         pontos_ativos=len(linhas),incidencias_totais=sum(totais))
    fluxos=[canal_em_blocos(lado,canal) for lado,canal in enumerate(mic)]
    for esquerda,direita in zip(*fluxos,strict=True):
        if isinstance(esquerda,int):
            if esquerda!=direita: raise ValueError("As cócleas deixaram de compartilhar a janela amostral")
        else:
            if not isinstance(direita,tuple): raise ValueError("A transdução bilateral terminou em instantes distintos")
            for linhas,resultado in (esquerda,direita):
                origens.append(linhas)
                audit.append(resultado)
    if len(audit)!=2: raise ValueError("Alistamento bilateral incompleto")
    meta=dict(schema=SCHEMA,taxa_hz=FS,audio_s=mic.shape[1]/FS,mic_sha256=hash_mic,
              borda_sha256=hashes,colunas=["faixa","posicao","primeira_incidencia_s","magnitude_primeira_incidencia","total_incidencias_positivas"],
              capacidade_por_faixa=capacidade,origens=origens,audit=audit)
    if saida.exists():raise FileExistsError(saida)
    tmp=saida.with_suffix(".parcial")
    with tmp.open("wb") as arq:
        with gzip.GzipFile(filename="",mode="wb",fileobj=arq,mtime=0) as gz:
            gz.write(json.dumps(meta,separators=(",",":"),allow_nan=False).encode())
    tmp.replace(saida)
    return meta

if __name__=="__main__":
    ap=argparse.ArgumentParser(description=__doc__)
    for nome in ("borda","mic_pa_npy","saida","check_dir"):ap.add_argument(nome,type=Path)
    args=ap.parse_args()
    res=processar(np.load(args.mic_pa_npy,mmap_mode="r",allow_pickle=False),args.borda,args.saida,args.check_dir)
    print(json.dumps(res["audit"]))
