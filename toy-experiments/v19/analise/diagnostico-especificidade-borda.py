from pathlib import Path
import numpy as np
p=Path(__file__).resolve().parents[1]/'visual/som'
fs=['baiocchi','kolodin','coleman','bach-chaconne-goldstein']
def metric(vec):
 v=np.asarray(vec); v=v/np.linalg.norm(v,axis=1)[:,None]; m=v@v.T
 a=m[:3,:3][np.triu_indices(3,1)].mean();b=m[:3,3].mean();return np.array([a,b,a-b])
def scores(inputs, outputs):
 null=[]
 for a,v in zip(inputs,outputs):
  z=np.empty_like(v);z[np.argsort(a,kind='stable')]=np.sort(v);null.append(z)
 return [*metric(outputs),metric(null)[2]]
for lag in (0,1,5,20):
 a=[];b=[];c=[]
 i,j=np.triu_indices(64,1)
 for f in fs:
  x=np.memmap(p/(f+'-184.bin'),dtype='u1',mode='r',shape=(18400,64,16)).mean(axis=2)
  x,y=(x[:-lag],x[lag:]) if lag else (x,x)
  a.append((x.mean(0)[i]+y.mean(0)[j])/2)
  b.append((x.T@y)[i,j]/len(x))
  # Retira coincidências esperadas com as mesmas marginais, sem rótulos
  c.append(np.maximum(0,b[-1]-x.mean(0)[i]*y.mean(0)[j]))
 print(lag, np.round([scores(a,b),scores(a,c)],5).tolist())
