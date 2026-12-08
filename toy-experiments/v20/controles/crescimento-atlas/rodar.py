"""Controle síncrono em coordenadas Three mm, com crescimento do modelo original."""
from collections import deque
from pathlib import Path
import base64,hashlib,json,math,subprocess,sys
import numpy as np
from scipy.spatial import cKDTree
D=Path(__file__).resolve().parent
sys.path.insert(0,str(D))
from percorrimento_local import PontaLivre
file=D/'entrada.json'
audio=Path(sys.argv[2])
hashfile=lambda x:hashlib.sha256(x.read_bytes()).hexdigest()
source=json.loads(file.read_bytes())
assert hashfile(audio)==source['sha256_audio']
atlas_path=Path(sys.argv[1]).resolve()
g=json.loads(subprocess.check_output(['node',str(D/'nativo.mjs'),str(atlas_path),str(file)]))
# Same constants as the earlier growth control, in mm and ms.
from types import SimpleNamespace
c=SimpleNamespace(passo=.1, velocidade=.3, pulso=20., ganho=.02, glut=.04,
                  alcance_ustr=.06, expiracao_sinal=2.)
# Independently check that the native transducer layout and binary band counts match.
sys.path.insert(0,str(D.parents[2]/'v18/borda'))
from pontos import construir
coch=(atlas_path/'v19-origens.bin').read_bytes()
assert len(coch)==13*21731
assert list(np.bincount(np.frombuffer(coch,dtype='u1',offset=12*21731),minlength=64))==[len(p['limiar_db']) for p in construir()]
queue=deque(sorted((float(t),side,int(b),int(p),float(m)) for b,p,t,m in source['events'] for side in (0,1)))
geometry={(i,f['band'],f['point']):f for i,ear in enumerate(g['positions']) for f in ear}
models={}
releases=[]
maximum=queue[-1][0]+4*c.pulso
duration=float(np.ceil(maximum/c.passo)*c.passo)
for i in range(round(duration/c.passo)+1):
    t=i*c.passo
    while queue and queue[0][0]<=t+1e-9:
        s,l,b,f,m=queue.popleft()
        key=l,b,f
        if key not in models:
            geo=geometry[key]
            o=np.asarray(geo['origin'])
            via=deque(np.asarray(geo['guide']))
            models[key]=PontaLivre(o,c.velocidade,c.pulso,c.ganho),via,[[s,*o.tolist()]]
        models[key][0].incidiu_na_origem(s,m)
    for key,(p,via,coords) in models.items():
        for origin,m in p.chegou_na_ponta(t):
            releases.append([round(t,7),*p.posicao.tolist(),m])
        assert via,"Fora do corredor: é necessário acoplar campo e detecção no SDOM."
        while via and np.linalg.norm(via[0]-p.posicao)<1e-8:via.popleft()
        assert via,"Fora do corredor: é necessário acoplar campo e detecção no SDOM."
        d=via[0]-p.posicao
        _,b=p.avancar(t,c.passo,d,np.linalg.norm(d))
        if np.linalg.norm(b-np.asarray(coords[-1][1:]))>0:
            coords.append([round(t+c.passo,7),*b.tolist()])
centers=np.vstack([np.frombuffer(base64.b64decode(p),dtype='<f4').reshape(-1,3) for p in g['ustr']])
assert len(centers)==213000
tree=cKDTree(centers)
dist=float(np.min(tree.query(np.asarray(releases)[:,1:4])[0]))
assert dist>c.alcance_ustr+c.glut, (dist,c.alcance_ustr+c.glut)
paths=[]
for (side,band,point),(p,via,coords) in sorted(models.items()):
    d=np.asarray([p.posicao,*via])
    falta=float(np.linalg.norm(np.diff(d,axis=0),axis=1).sum())
    paths.append(dict(side=side,band=band,point=point,points=coords,cresceu_mm=p.comprimento,falta_mm=falta))
assert len(releases)==2*len(source['events']) and len(paths)==12
out=dict(schema='emergence.crescimento.v1',duration_ms=round(duration+c.passo,7),
 release=dict(radius_mm=c.glut,expiry_ms=c.expiracao_sinal, decay_ms=c.expiracao_sinal,kernel='max(1-d²/r²,0)²·exp(-age/decay)·magnitude; expire at age ≥ expiry'),
 paths=paths,releases=releases,units=[],user_audio_sha256=hashfile(audio),
 input_sha256=hashfile(file),audio_window_ms=source['intervalo_source_ms'],
 atlas_sha256=g['atlas_sha256'],cochlea_sha256=g['cochlea_sha256'],
 geometry='origens individuais V18/V19 na posição do atlas; guias existentes explicitamente usados como corredor; sem direção emergente no corredor',
 population=213000,min_release_to_ustr_center_mm=dist,max_detection_bound_mm=c.alcance_ustr+c.glut,
 dt_ms=c.passo)
target=Path(sys.argv[3]);target.write_text(json.dumps(out,ensure_ascii=False,separators=(',',':'),allow_nan=False))
print(json.dumps({k:v for k,v in out.items() if k not in ('paths','releases','units')},ensure_ascii=False))
print('file',target,'hash',hashfile(target),'releases',len(releases),'paths',[(p['side'],p['band'],p['point'],len(p['points']),round(p['cresceu_mm'],5),round(p['falta_mm'],5)) for p in paths])
