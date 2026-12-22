#!/usr/bin/env python3
"""Paints the barley field on lyn.theill.com's front page: "kornmod", summer lightning too far away to hear.

    uv run --with numpy --with skia-python --with "pillow>=11.3" python3 site/field/paint.py

One scene at dusk and in the morning, in layers of 2400 x 1600 that the page stacks in register:
  dusk, morning              sky, cloud bank, horizon with a village church, and the field
  dusk-front0/1              the nearest stalks, transparent, in front of the Lyn window (two layers, so they sway apart)
  morning-front              the same stalks by daylight
  flash0..2                  the cloud lit from inside, on black, for mix-blend-mode: screen
Writes AVIF and WebP into site/field/media/, each 2400 (or 2000) wide and 1200 wide for phones. Everything is seeded,
so a run gives the same picture; site/field.py copies the files into the site.
"""
import math
import random
import sys
from pathlib import Path

import numpy as np
import skia
from PIL import Image

MEDIA = Path(__file__).resolve().parent / "media"
W, H = 2400, 1600
HOR = int(H * .665)


def save(image, name, width, quality, alpha=False):
    """One layer at two widths, as AVIF and WebP."""
    for w in (width, 1200):
        small = image.resize((w, round(w * H / W)), Image.LANCZOS) if w != image.width else image
        small.save(MEDIA / f"{name}-{w}.avif", quality=quality - 22, speed=3)
        small.save(MEDIA / f"{name}-{w}.webp", quality=quality, method=6, **({"alpha_quality": 80} if alpha else {}))


def paint(out):
    def noise(w,h,fx,fy,seed):
        r=np.random.default_rng(seed); g=r.random((int(fy)+3,int(fx)+3))
        x=np.linspace(0,fx,w,endpoint=False); y=np.linspace(0,fy,h,endpoint=False)
        xi=x.astype(int); yi=y.astype(int); u=x-xi; v=y-yi
        u=u*u*u*(u*(u*6-15)+10); v=(v*v*v*(v*(v*6-15)+10))[:,None]
        a=g[np.ix_(yi,xi)]; b=g[np.ix_(yi,xi+1)]; c=g[np.ix_(yi+1,xi)]; d=g[np.ix_(yi+1,xi+1)]
        return (a*(1-u)+b*u)*(1-v)+(c*(1-u)+d*u)*v
    def fbm(fx,fy,o,seed,billow=False,gain=.5):
        t=np.zeros((H,W)); amp=1; s=0
        for i in range(o):
            n=noise(W,H,fx*2**i,fy*2**i,seed+i)
            if billow: n=1-np.abs(2*n-1)
            t+=amp*n; s+=amp; amp*=gain
        return t/s
    def hexc(h): return np.array([int(h[i:i+2],16) for i in(1,3,5)])/255.
    def ramp(stops,t):
        ks=[k for k,_ in stops]; cs=np.array([hexc(c) for _,c in stops]); return np.stack([np.interp(t,ks,cs[:,i]) for i in range(3)],-1)
    def ss(a,b,x): t=np.clip((x-a)/(b-a),0,1); return t*t*(3-2*t)
    P={'dusk':dict(sky=[(0,'#0d1a2b'),(.25,'#16293f'),(.5,'#2b4a66'),(.72,'#5b7c8f'),(.88,'#b9a98c'),(.96,'#e3b983'),(1,'#e9c08c')],
      cloud_dark='#1c2d42',cloud_lit='#8e9aa3',edge='#e6bd8d',wisp='#c7b59d',tree='#111b26',fieldfar='#5a5444',fieldnear='#10151b',
      stem=['#272a26','#35352b','#443f2e'],ear=['#5a4f35','#72623e','#8d784a'],awn='#d8bd84',awna=.40),
     'morning':dict(sky=[(0,'#5f9cc6'),(.25,'#83b4d2'),(.5,'#aecfde'),(.72,'#d4e3e2'),(.88,'#f1ead2'),(1,'#fbeed0')],
      cloud_dark='#a9bfcc',cloud_lit='#ffffff',edge='#fff6df',wisp='#ffffff',tree='#5f7f7c',fieldfar='#e0c987',fieldnear='#a07d35',
      stem=['#a98d45','#bfa253','#8e7c3c'],ear=['#c79d45','#dcb75f','#edcf82'],awn='#fff0bd',awna=.6)}[out]
    Y,X=np.mgrid[0:H,0:W]; ty=np.clip(Y/HOR,0,1); nx=X/W
    sky=ramp(P['sky'],ty)
    # warmth is strongest left of centre on the horizon
    if out=='dusk':
        w=np.exp(-((nx-.16)/.5)**2)*ss(.55,1,ty); cool=ramp([(0,'#0d1a2b'),(.5,'#2b4a66'),(1,'#6f8996')],ty)
        sky=cool+(sky-cool)*np.clip(w*1.15+.12,0,1)[...,None]
    warp=fbm(5,4,4,90)-.5
    wi=fbm(3,16,6,40); wisp=ss(.52,.78,wi+warp*.25)*ss(.05,.5,ty)*(1-ss(.93,1,ty)*.4)
    sky=sky*(1-.38*wisp[...,None])+hexc(P['wisp'])*.38*wisp[...,None]
    # towering cloud bank: thousands of round puffs, lit as one relief
    def bank(x):
        bump=.055*np.sin(x*41+1.3)*np.sin(x*17+.4)+.040*np.sin(x*73+2)+.022*np.sin(x*131)
        return (.985+bump*np.clip((np.exp(-((x-.72)/.24)**2)),.12,1))-.60*np.exp(-((x-.73)/.125)**2)-.30*np.exp(-((x-.93)/.11)**2)-.36*np.exp(-((x-.54)/.065)**2)-.10*np.exp(-((x-.63)/.03)**2)-.14*np.exp(-((x-.36)/.09)**2)-.11*np.exp(-((x-.05)/.10)**2)-.05
    rp=np.random.default_rng(12); Z=np.full((H,W),-1e4); 
    def puff(cx,cy,r,z0):
        x0,x1=max(0,int(cx-r)),min(W,int(cx+r)+1); y0,y1=max(0,int(cy-r*.9)),min(HOR+2,int(cy+r*.9)+1)
        if x0>=x1 or y0>=y1: return
        yy,xx=np.mgrid[y0:y1,x0:x1]; q=r*r-(xx-cx)**2-((yy-cy)/.9)**2; m=q>0
        z=np.where(m,z0+np.sqrt(np.maximum(q,0))*.9,-1e4); Z[y0:y1,x0:x1]=np.maximum(Z[y0:y1,x0:x1],z)
    for n_,r0,r1,edge in((330,60,125,0),(520,26,60,1),(1700,26,62,.0),(5200,11,30,.0),(11000,5,13,.0)):
        for _ in range(n_):
            x=rp.random()*1.1-.05; tp=bank(x); u=0. if edge else rp.random()**(1.0 if r0>55 else 1.5); r=rp.uniform(r0,r1)*(0.55+.65*min(1,(1-tp)*1.6))
            y=tp+(1.02-tp)*u; cy=y*HOR+r*.75; cx=x*W
            zz=Z[int(np.clip(cy,0,HOR-1)),int(np.clip(cx,0,W-1))]
            base=(1-u)*-20+u*60
            if edge: puff(cx+rp.normal()*14,tp*HOR+r*rp.uniform(-.15,.8),r,-55); continue
            if r0<55 and zz<-1e3: 
                if y*HOR+r*.75<tp*HOR+8: continue
                zz=base
            puff(cx,cy,r,(base if r0>55 else zz-r*.42))
    def blur(a,r):
        k=int(r*3); w_=np.exp(-(np.arange(-k,k+1)/r)**2/2); w_/=w_.sum()
        n_=a.shape[0]; 
        for ax in(0,1):
            pad=[(0,0),(0,0)]; pad[ax]=(k,k); p_=np.pad(a,pad,mode='edge')
            F=np.fft.rfft(p_,axis=ax,n=p_.shape[ax]+2*k); K=np.fft.rfft(w_,n=p_.shape[ax]+2*k)
            o=np.fft.irfft(F*(K[:,None] if ax==0 else K[None]),axis=ax); a=np.take(o,range(2*k,2*k+a.shape[ax]),axis=ax)
        return a
    mask=(Z>-1e3).astype(float)
    # frayed, windblown edges
    wx=(fbm(34,24,4,60)-.5)*26; wy=(fbm(34,24,4,70)-.5)*22
    ix=np.clip((X+wx).astype(int),0,W-1); iy=np.clip((Y+wy).astype(int),0,H-1)
    near=blur(np.where(mask>0,Z,0),14)/np.maximum(blur(mask,14),.02); Zs=np.where(mask>0,Z,np.clip(near,-80,120)); Zs=Zs[iy,ix]; mask=mask[iy,ix]
    dens=blur(mask,3.2)*.75+blur(mask,9)*.25; dens=ss(.12,.92,dens)
    z1=blur(Zs,2.2); z2=blur(Zs,9); z3=blur(Zs,34)
    def nrm(z,s_):
        gy,gx=np.gradient(z); n_=np.stack([-gx*s_,-gy*s_,np.ones_like(z)],-1); return n_/np.linalg.norm(n_,axis=-1,keepdims=True)
    N=nrm(z1,.55)*.40+nrm(z2,1.0)*.40+nrm(z3,1.6)*.35; N/=np.linalg.norm(N,axis=-1,keepdims=True)
    ao=np.clip(.5+(z1-z3)/85,0,1)
    L=np.array([-.72,.18,.42]) if out=='dusk' else np.array([-.55,-.62,.5]); L=L/np.linalg.norm(L)
    dif=np.clip((N@L)*.75+.25,0,1); top_=np.clip(-N[...,1]*.6+.4,0,1)
    shade=np.clip(dif*.62+top_*.18+ao*.30-.14,0,1)
    if out=='morning': shade=shade**.62
    col=hexc(P['cloud_dark'])*(1-shade[...,None])+hexc(P['cloud_lit'])*shade[...,None]
    wl=(np.clip(N@np.array([-.86,.42,.28]),0,1)**1.5)*ss(.15,1,ty)*np.clip(1.25-nx*1.15,.06,1)*(1.0 if out=='dusk' else .6)
    col=col+(hexc(P['edge'])-col)*np.clip(wl,0,.85)[...,None]
    haze=ss(.66,1.0,ty)*.80
    col=col*(1-haze[...,None])+sky*haze[...,None]
    img=sky*(1-dens[...,None])+col*dens[...,None]
    if out=='dusk':
        st=np.zeros((H,W)); r=np.random.default_rng(3)
        for _ in range(260):
            y=int(r.random()**1.6*H*.40); x=int(r.random()*W); st[y,x]=r.random()**3*.9
            if st[y,x]>.5 and x+1<W: st[y,x+1]=st[y+1,x]=st[y,x]*.35
        img=img+st[...,None]*(1-dens[...,None])*np.array([.9,.95,1])
    img=np.clip(img,0,1)
    def flash(cx,cy,r,seed,strength=1):
        dx=(nx-cx)*W; dy=(ty-cy)*HOR; d=np.sqrt(dx**2+(dy*1.15)**2)/W
        fall=np.exp(-(d/r)**1.15)
        dirn=np.stack([-dx,-dy,np.full_like(dx,360.)],-1); dirn/=np.linalg.norm(dirn,axis=-1,keepdims=True)
        lamb=np.clip((N*dirn).sum(-1)*.8+.2,0,1)**1.6
        inside=dens*fall*(lamb*.95+.20*(1-ao))
        air=fall**.8*.20*(1-dens)+np.exp(-(d/(r*2.4))**1.3)*.05
        fl=(inside+air)*strength*(1-ss(.93,1.0,Y/HOR)*.6)*(Y<HOR+2)
        hot=np.clip(inside-.62,0,1)
        c=hexc('#9cc4f7')*fl[...,None]+np.array([1,.95,.86])*hot[...,None]*.75
        fld=(Y>=HOR)*np.exp(-((nx-cx)/.28)**2)*np.exp(-(Y-HOR)/(H*.10))*.07*strength
        return np.clip(c+hexc('#9cc4f7')*fld[...,None],0,1)
    def rgba(a): return np.dstack([(np.clip(a,0,1)*255).astype(np.uint8),np.full(a.shape[:2],255,np.uint8)])
    surf=skia.Surface(W,H); cv=surf.getCanvas(); cv.drawImage(skia.Image.fromarray(rgba(img),colorType=skia.kRGBA_8888_ColorType),0,0)
    R=random.Random(4)
    def c4(h,a=1): r,g_,b_=hexc(h); return skia.Color4f(float(r),float(g_),float(b_),a)
    def mix(a,b_,t): x=hexc(a)*(1-t)+hexc(b_)*t; return '#%02x%02x%02x'%tuple(int(v*255) for v in x)
    # tree line, farm and a village church
    tr=skia.Paint(AntiAlias=True,Color4f=c4(P['tree'],.92))
    p=skia.Path(); p.moveTo(0,HOR+6); x=0
    while x<W:
        h=7+11*noise(1,1,1,1,int(x/9))[0,0]+ (16 if .40<x/W<.485 else 0)*math.sin((x/W-.40)/.085*math.pi if .40<x/W<.485 else 0)
        p.lineTo(x,HOR-h); x+=R.uniform(3,8)
    p.lineTo(W,HOR+6); p.close(); cv.drawPath(p,tr)
    cx=W*.35; c=skia.Path()
    for pts in ([(0,0),(0,-46),(5,-46),(5,-53),(10,-53),(10,-60),(18,-60),(18,-53),(23,-53),(23,-46),(28,-46),(28,0)],[(28,0),(28,-22),(36,-34),(84,-34),(92,-22),(92,0)]):
        c.moveTo(cx+pts[0][0],HOR+2+pts[0][1]); [c.lineTo(cx+a,HOR+2+b_) for a,b_ in pts[1:]]; c.close()
    cv.drawPath(c,skia.Paint(AntiAlias=True,Color4f=c4(mix(P['tree'],'#ffffff',.10 if out=='dusk' else .55))))
    if out=='dusk':
        for wx in(46,60,74): cv.drawRect(skia.Rect.MakeXYWH(cx+wx,HOR-15,4,8),skia.Paint(Color4f=c4('#ffd489',.95),AntiAlias=True))
    # the field
    grad=skia.GradientShader.MakeLinear([(0,HOR),(0,H)],[skia.Color4f(*c4(P['fieldfar'])).toColor(),skia.Color4f(*c4(mix(P['fieldfar'],P['fieldnear'],.6))).toColor(),skia.Color4f(*c4(P['fieldnear'])).toColor()],[0,.3,1])
    cv.drawRect(skia.Rect.MakeLTRB(0,HOR,W,H),skia.Paint(Shader=grad))
    def barley(cv,x,y,s,R,t,far):
        """one stalk rooted at (x,y), s = height; t 0 far .. 1 near"""
        lean=R.uniform(-.10,.20)*s; tipx,tipy=x+lean,y-s
        stem=mix(P['fieldfar'],R.choice(P['stem']),t); ear=mix(P['fieldfar'],R.choice(P['ear']),min(1,t+.1))
        pa=skia.Paint(AntiAlias=True,Style=skia.Paint.kStroke_Style,StrokeWidth=max(.7,s*.0085),Color4f=c4(stem),StrokeCap=skia.Paint.kRound_Cap)
        q=skia.Path(); q.moveTo(x,y); q.quadTo(x+lean*.15,y-s*.6,tipx,tipy); cv.drawPath(q,pa)
        d=1 if lean>0 else -1; bend=R.uniform(.25,1.15)*d; L=s*R.uniform(.19,.26); a=-math.pi/2+math.atan2(lean,s)
        n=11 if s>200 else (8 if s>90 else 5); px,py=tipx,tipy; pts=[]
        for i in range(n):
            aa=a+bend*(i/n)**1.2; px+=math.cos(aa)*L/n; py+=math.sin(aa)*L/n; pts.append((px,py,aa))
        aw=skia.Paint(AntiAlias=True,Style=skia.Paint.kStroke_Style,StrokeWidth=max(.5,s*.0026),Color4f=c4(mix(P['fieldfar'],P['awn'],min(1,t+.25)),P['awna']))
        ap=skia.Path()
        for i,(ex,ey,aa) in enumerate(pts):
            for sd in(-1,1):
                al=aa+sd*R.uniform(.10,.30); l=L*R.uniform(.85,1.25)*(1-.25*i/n); ap.moveTo(ex,ey)
                ap.quadTo(ex+math.cos(al)*l*.55,ey+math.sin(al)*l*.55,ex+math.cos(al+.10*d)*l,ey+math.sin(al+.10*d)*l)
        cv.drawPath(ap,aw)
        kw=L*.085; step_=L/n
        if s<90:
            ep=skia.Path(); ep.moveTo(tipx,tipy); [ep.lineTo(e[0],e[1]) for e in pts]
            cv.drawPath(ep,skia.Paint(AntiAlias=True,Style=skia.Paint.kStroke_Style,StrokeWidth=max(1.1,s*.030),Color4f=c4(ear),StrokeCap=skia.Paint.kRound_Cap))
        else:
            dark=mix(ear,P['fieldnear'],.55); hi=mix(ear,P['awn'],.42)
            for i,(ex,ey,aa) in enumerate(pts):
                sc=.62+.5*math.sin((i+.9)/n*math.pi*.84)
                for sd in(-1,1,0):
                    cv.save(); cv.translate(ex,ey); cv.rotate(math.degrees(aa)+sd*21); w_=kw*sc*(.62 if sd else .5); l_=step_*1.55
                    k=skia.Path(); k.moveTo(-step_*.5,0); k.cubicTo(-step_*.1,-w_*1.25,l_*.55,-w_*1.0,l_,0); k.cubicTo(l_*.55,w_*1.0,-step_*.1,w_*1.25,-step_*.5,0); k.close()
                    o1=sd*kw*.62*sc; cv.translate(0,o1)
                    sh=skia.GradientShader.MakeLinear([(-step_*.5,0),(l_,0)],[skia.Color4f(*c4(dark)).toColor(),skia.Color4f(*c4(hi if sd!=1 else ear)).toColor()])
                    cv.drawPath(k,skia.Paint(AntiAlias=True,Shader=sh)); cv.restore()
        if s>150 and R.random()<.55:
            lp=skia.Path(); ly=y-s*R.uniform(.35,.65); lx=x+lean*.3; ld=R.choice((-1,1)); l=s*R.uniform(.22,.36)
            lp.moveTo(lx,ly); lp.quadTo(lx+ld*l*.45,ly-l*.75,lx+ld*l,ly-l*.18); lp.quadTo(lx+ld*l*.42,ly-l*.60,lx,ly+s*.018); lp.close()
            cv.drawPath(lp,skia.Paint(AntiAlias=True,Color4f=c4(mix(stem,P['ear'][0],.25))))
    y=HOR+3.; 
    while y<H*.86:
        t=(y-HOR)/(H-HOR); s=9+t**1.15*330; step=max(2.4,s*.075)
        x=-20+R.uniform(0,step)
        while x<W+20: barley(cv,x,y+s*.55,s*R.uniform(.85,1.12),R,min(1,t*1.25),1); x+=step*R.uniform(.5,1.6)
        # darkness gathers between the rows
        cv.drawRect(skia.Rect.MakeLTRB(0,y+s*.35,W,H),skia.Paint(Color4f=c4(P['fieldnear'],.06 if out=='dusk' else .035)))
        y+=max(3.2,s*.13)
    base=surf.makeImageSnapshot().toarray(colorType=skia.kRGBA_8888_ColorType)[...,:3]
    def light(rgb,all_=False):
        if out!='dusk': return rgb
        m=(Y>HOR-2)|all_; k_=np.exp(-((nx-.16)/.34)**2)[...,None]; dp=np.clip((Y-HOR)/(H-HOR),0,1)[...,None]
        t_=(np.array([.60,.70,.86])*(1-k_)+np.array([1.18,1.02,.82])*k_)*(1.05-.45*dp)
        return np.where(m[...,None],np.clip(rgb*t_,0,255),rgb).astype(np.uint8)
    base=light(base)
    save(Image.fromarray(base), out, 2400, 82)
    # foreground stalks, transparent, two layers for a slow sway
    fronts=[]
    for layer,(y0,hs,st) in enumerate([(H*1.02,(360,520),15),(H*1.10,(470,720),34)]):
        s2=skia.Surface(W,H); c2=s2.getCanvas(); c2.clear(skia.Color4f(0,0,0,0)); R2=random.Random(20+layer)
        x=-60
        while x<W+60: hh=R2.uniform(*hs)*(.70 if .30<x/W<.415 else 1); barley(c2,x,y0+R2.uniform(0,60),hh,R2,1,0); x+=st*R2.uniform(.4,1.7)
        g2=skia.GradientShader.MakeLinear([(0,H*.90),(0,H)],[skia.Color4f(*c4(P['fieldnear'],0)).toColor(),skia.Color4f(*c4(P['fieldnear'],1)).toColor()])
        if out=='dusk' or layer==1: c2.drawRect(skia.Rect.MakeLTRB(0,H*.9,W,H),skia.Paint(Shader=g2))
        a=s2.makeImageSnapshot().toarray(colorType=skia.kRGBA_8888_ColorType,alphaType=skia.kUnpremul_AlphaType)
        a=a.copy(); a[...,:3]=light(a[...,:3],True)
        fronts.append(Image.fromarray(a))
    if out=='dusk':
        for i,a in enumerate(fronts): save(a,f'dusk-front{i}',2000,74,True)
        for i,a in enumerate([(.735,.58,.155,1.0),(.93,.80,.12,2),(.54,.80,.11,3)]):
            lit=Image.fromarray((flash(*a[:3],1,1.35 if i==0 else 1.2)*255).astype(np.uint8))
            for ext,q in(('avif',58),('webp',80)): lit.resize((1200,800),Image.LANCZOS).save(MEDIA/f'flash{i}-1200.{ext}',quality=q)
    else:
        fronts[0].alpha_composite(fronts[1]); save(fronts[0],'morning-front',2000,74,True)


if __name__ == "__main__":
    MEDIA.mkdir(exist_ok=True)
    for scene in sys.argv[1:] or ("dusk", "morning"):
        paint(scene)
