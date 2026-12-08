import json,struct,gzip,base64,sys,statistics
r=json.load(open(sys.argv[1]))
r['focus_mm']=[statistics.mean((p['points'][0][k]+p['points'][-1][k])/2 for p in r['paths'] if p['side']==0) for k in (1,2,3)]
def uvar(n):
    z=bytearray()
    while n>=128:
        z.append(n&127|128);n>>=7
    z.append(n)
    return z
def zig(n):return (n<<1)^(n>>31)
def pos(p):return struct.unpack('<3i',struct.pack('<3f',*p))
def sign(n):return ((n+2**31)%2**32)-2**31
for path in r['paths']:
    points=path.pop('points');path['first']=points[0]
    buf=bytearray();last=pos(points[0][1:]);tick=0
    for t,*coords in points[1:]:
        nexttick=round(t*10);assert abs(t-nexttick/10)<1e-8
        buf.extend(uvar(nexttick-tick));tick=nexttick
        nxt=pos(coords)
        for a,b in zip(nxt,last):buf.extend(uvar(zig(sign(a-b))))
        last=nxt
    path['point_count']=len(points)
    path['f32_deltas']=base64.b64encode(buf).decode()
r['encoding']='f32-varint-delta-v1'
out=json.dumps(r,ensure_ascii=False,separators=(',',':'),allow_nan=False).encode()
open(sys.argv[2],'wb').write(gzip.compress(out,compresslevel=9,mtime=0))
