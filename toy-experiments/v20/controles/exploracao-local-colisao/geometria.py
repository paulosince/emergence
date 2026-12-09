import math
def add(a,b):return tuple(x+y for x,y in zip(a,b))
def sub(a,b):return tuple(x-y for x,y in zip(a,b))
def mul(a,k):return tuple(x*k for x in a)
def dot(a,b):return sum(x*y for x,y in zip(a,b))
def norm(a):return math.sqrt(dot(a,a))
def unit(a):return mul(a,1/norm(a))
def clamp(q):return max(0,min(1,q))
def point_segment(p,a,b):
    v=sub(b,a);v2=dot(v,v)
    return sub(p,add(a,mul(v,clamp(dot(sub(p,a),v)/v2)))) if v2 else sub(p,a)
def segment_distance(a,b,c,d):
    u,v,w=sub(b,a),sub(d,c),sub(a,c)
    uu,uv,vv=dot(u,u),dot(u,v),dot(v,v);den=uu*vv-uv*uv
    gaps=[norm(point_segment(p,c,d)) for p in (a,b)]+[norm(point_segment(p,a,b)) for p in (c,d)]
    if den>1e-28:
        uw,vw=dot(u,w),dot(v,w)
        s,t=(uv*vw-vv*uw)/den,(uu*vw-uv*uw)/den
        if 0<s<1 and 0<t<1:gaps.append(norm(sub(add(w,mul(u,s)),mul(v,t))))
    return min(gaps)
def bbox_near(a,b,c,d,gap):
    return all(max(min(x,y),min(z,w))-min(max(x,y),max(z,w))<gap for x,y,z,w in zip(a,b,c,d))
