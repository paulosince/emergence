"""Executar com OPENBLAS_NUM_THREADS=1 python sonda.py /caminho/v19/visual/som"""
import sys
from pathlib import Path
import numpy as np
p=Path(sys.argv[1])
files=['alciatore-183','baiocchi-184','kolodin-184','coleman-184','bach-chaconne-goldstein-184']
def load(f):
 n=int(f.split('-')[-1])*100
 return np.memmap(p/(f+'.bin'),dtype='u1',mode='r',shape=(n,64,16)).mean(2).astype('f')
xs=[load(f) for f in files]
def gap(v):
 v=np.array(v,dtype=float)
 v/=np.linalg.norm(v,axis=1)[:,None]
 m=v@v.T
 return m[:3,:3][np.triu_indices(3,1)].mean()-m[:3,3].mean()
logs=[]
for seed in range(16):
 rng=np.random.default_rng(seed)
 idx=np.array([rng.choice(64,8,replace=False) for _ in range(96)])
 y=rng.uniform(-.02,.02,idx.shape)
 def w(t):
  z=y/np.sqrt(1-y*y)*np.exp(t/(4*346.3615))
  rho=(1+z/np.hypot(1,z))/2
  a=np.zeros((64,96),'f')
  a[idx,np.arange(96)[:,None]]=(1+4.41*rho)
  return a
 base=w(0)
 train=xs[0]@base
 for t in [0,86400]:
  for norm in [False,True]:
   a=w(t)
   if norm:a*=base.sum(axis=0)/a.sum(axis=0)
   inp=[x@(base>0).astype('f') for x in xs[1:]]
   vals=[x@a for x in xs[1:]]
   for q in [.75,.9,.97]:
    th=np.quantile(train,q,axis=0)
    v=[(u>th).sum(axis=0) for u in vals]
    null=[]
    for n,i in zip(v,inp):
     z=np.empty_like(n);z[np.argsort(i.sum(0),kind='stable')]=np.sort(n);null.append(z)
    logs.append([seed,t,norm,q,gap(v),gap(v)-gap(null)])
a=np.array(logs)
for q in [.75,.9,.97]:
 for norm in [False,True]:
  def pick(t):return a[(a[:,1]==t)&(a[:,2]==norm)&(a[:,3]==q),4:]
  d=pick(0)-pick(86400)
  print(q,norm,'base',pick(0).mean(0),'day',pick(86400).mean(0),'wins',(d>0).sum(0))
