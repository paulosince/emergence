import math,sys
OUT=sys.argv[1]
C=['#257de0','#f47230','#00b894']; T1='#191919'; T2='#666666'; GR='#e6e6e6'
def chart(fn,title,sub,xs,series,ylab,log=False,ymax=None,ymin=None,fmt=lambda v:f"{v:g}"):
    W,H=900,420; L,R,Tp,B=70,250,70,60; pw,ph=W-L-R,H-Tp-B
    vals=[v for _,ys,_ in series for v in ys if v is not None]
    lo=ymin if ymin is not None else 0; hi=ymax or max(vals)
    def Y(v):
        if log: return Tp+ph-(math.log10(v)-math.log10(lo))/(math.log10(hi)-math.log10(lo))*ph
        return Tp+ph-(v-lo)/(hi-lo)*ph
    X=lambda i:L+pw*i/(len(xs)-1)
    s=[f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" font-family="system-ui,Arial,sans-serif">',
       f'<rect width="{W}" height="{H}" fill="#ffffff"/>',
       f'<text x="{L}" y="28" font-size="16" font-weight="600" fill="{T1}">{title}</text>',
       f'<text x="{L}" y="48" font-size="12" fill="{T2}">{sub}</text>']
    ticks=[10**k for k in range(int(math.log10(lo)),int(math.log10(hi))+1)] if log else [lo+(hi-lo)*k/4 for k in range(5)]
    for t in ticks:
        y=Y(t); s.append(f'<line x1="{L}" x2="{L+pw}" y1="{y:.1f}" y2="{y:.1f}" stroke="{GR}" stroke-width="1"/>')
        s.append(f'<text x="{L-8}" y="{y+4:.1f}" font-size="11" fill="{T2}" text-anchor="end">{fmt(t)}</text>')
    s.append(f'<text x="16" y="{Tp+ph/2}" font-size="11" fill="{T2}" transform="rotate(-90 16 {Tp+ph/2})" text-anchor="middle">{ylab}</text>')
    for i,x in enumerate(xs):
        s.append(f'<text x="{X(i):.1f}" y="{Tp+ph+20}" font-size="11" fill="{T2}" text-anchor="middle">{x}</text>')
    s.append(f'<line x1="{L}" x2="{L+pw}" y1="{Tp+ph}" y2="{Tp+ph}" stroke="#bdbdbd"/>')
    ends=[]
    for k,(name,ys,dash) in enumerate(series):
        pts=[(X(i),Y(v),v) for i,v in enumerate(ys) if v is not None]
        d=' '.join(('M' if j==0 else 'L')+f'{x:.1f},{y:.1f}' for j,(x,y,_) in enumerate(pts))
        s.append(f'<path d="{d}" fill="none" stroke="{C[k]}" stroke-width="2"' + (' stroke-dasharray="6 4"' if dash else '')+'/>')
        for (x,y,v),xl in zip(pts,[xs[i] for i,v in enumerate(ys) if v is not None]):
            s.append(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="4.5" fill="{C[k]}" stroke="#ffffff" stroke-width="2"><title>{name} · {xl}: {fmt(v)}</title></circle>')
        ends.append([pts[-1][1],name,C[k]])
    ends.sort()
    for j in range(1,len(ends)):
        if ends[j][0]-ends[j-1][0]<16: ends[j][0]=ends[j-1][0]+16
    for y,name,c in ends:
        s.append(f'<rect x="{L+pw+24}" y="{y-5:.1f}" width="10" height="10" rx="2" fill="{c}"/>')
        s.append(f'<text x="{L+pw+39}" y="{y+4:.1f}" font-size="11" fill="{T1}">{name}</text>')
    s.append('</svg>')
    open(f'{OUT}/{fn}','w').write('\n'.join(s))
G=['1 µm','100 nm','10 nm','1 nm','100 pm','10 pm','1 pm']
chart('t23a-convergencia-espacial.svg','T23-A · decisões que mudam com a grade espacial (política: mais próximo)',
 'percentual de casos com decisão binária ≠ referência racional · run 49845858866, idêntico em 8 jobs',G,
 [('envelope V20.4 (1000)',[13.1,1.0,0,0,0,0,0],False),
  ('escolha de crescimento (84 grupos)',[60/84*100,55/84*100,34/84*100,23/84*100,12/84*100,12/84*100,0],False),
  ('translação fora da grade (736)',[65/736*100,99/736*100,51/736*100,62/736*100,32/736*100,27/736*100,0],False)],
 '% dos casos',ymax=80,fmt=lambda v:f"{v:.0f}%" if v>=1 or v==0 else f"{v:.1f}%")
chart('t23a-custo-e2.svg','T23-A · custo do predicado exato E2 no envelope V20.4',
 'mediana ns/consulta, 15 lotes · escala log · controle Float64 não é candidato (não exato)',G,
 [('E2 · EPYC 9V74',[23.4,23.1,65.6,81.2,79.1,113.9,457.9],False),
  ('E2 · Neoverse-N2',[27.5,25.8,71.9,84.0,84.7,85.2,393.6],False),
  ('Float64 (controle) · EPYC 9V74',[27.5,26.9,27.0,29.4,27.0,26.9,28.9],True)],
 'ns por consulta (log)',log=True,ymin=10,ymax=1000)
