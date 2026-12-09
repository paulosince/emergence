import math,random
from itertools import combinations
from geometria import point_segment,segment_distance,bbox_near
import numpy as np
R_SKIN,R_SHAFT=.0225,.0036
EPS=1e-8
SEED=971
class Corredor:
    def __init__(self,center,enabled=True,seed=SEED):
        self.center=center;self.enabled=enabled;self.shafts=[]
        self.rng=[random.Random(seed+i*10007) for i in range(2)]
    def near(self,i,a,b,length):
        if not self.enabled:return None
        if np.linalg.norm(point_segment(self.center,a,b))<R_SKIN+R_SHAFT+EPS:return 'pele Uint'
        for j,c,d,arc in self.shafts:
            if i==j and length-arc<=.010:continue
            if bbox_near(a,b,c,d,2*R_SHAFT+EPS) and segment_distance(a,b,c,d)<2*R_SHAFT+EPS:
                return 'Upro própria' if j==i else 'outra Upro'
        return None
    def choose(self,i,a,d,length,step):
        h=d/np.linalg.norm(d);first=a+step*h
        hit=self.near(i,a,first,length)
        if hit is None:return first,None,None,0
        lo,hi=0.,1.
        for _ in range(14):
            mid=(lo+hi)/2
            if self.near(i,a,a+mid*step*h,length):hi=mid
            else:lo=mid
        if lo>=.2:return a+lo*step*h,hit,'aproximou',1
        failed=1; r=self.rng[i]
        for spread in (.14,.26,.44,.68,.94,1.25):
            for _ in range(8):
                v=h+np.asarray([r.gauss(0,spread) for _ in range(3)])
                v/=np.linalg.norm(v)
                for fraction in (1.,.60,.32):
                    q=a+fraction*step*v
                    if not self.near(i,a,q,length):return q,hit,'desviou',failed
                    failed+=1
        return a,hit,'pausou',failed
    def commit(self,i,a,b,length):
        self.shafts.append((i,a.copy(),b.copy(),length))
    def audit(self):
        gaps=[segment_distance(a,b,c,d)-2*R_SHAFT for (i,a,b,_),(j,c,d,_) in combinations(self.shafts,2) if i!=j]
        dd=min(gaps,default=999.)
        ds=min((np.linalg.norm(point_segment(self.center,a,b))-R_SKIN-R_SHAFT for _,a,b,_ in self.shafts),default=999.)
        if self.enabled:
            assert ds>=-EPS and dd>=-EPS,(ds,dd)
            for (i,a,b,arc),(j,c,d,later) in combinations(self.shafts,2):
                if i==j and later-np.linalg.norm(d-c)-arc>.010+EPS:
                    assert segment_distance(a,b,c,d)>=2*R_SHAFT-EPS
        return dict(skin_clearance_um=ds*1000.,between_upros_um=dd*1000.,segments=len(self.shafts),cross_pairs=len(gaps))
