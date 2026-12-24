"""trace.json -> the two daggers in 3D. blender --background --factory-startup --python blades.py -- out.blend
every part keeps the outline from the drawing; its thickness grows from the outline inward, so spikes end sharp and the blade has a real edge.
metres; the grip is at the origin, the point is up (+z), the face looks to -y, the cutting edge / outer side is -x"""
import bpy, json, math, sys, numpy as np
from mathutils import Vector, geometry
sys.path.insert(0,'.'); T=json.load(open('trace.json')); LONG=dict(red=1.04,blue=1.04)
COL='body light deep shell crack grip'.split()   # shared column names; the blue one: body=big blue light=light side deep=dark blue shell=white guard crack=the bolt grip=white grip
def area(p): return .5*sum(a[0]*b[1]-b[0]*a[1] for a,b in zip(p,p[1:]+p[:1]))
def inside(q,p):
    c=False
    for a,b in zip(p,p[1:]+p[:1]):
        if (a[1]>q[1])!=(b[1]>q[1]) and q[0]<(b[0]-a[0])*(q[1]-a[1])/(b[1]-a[1])+a[0]: c=not c
    return c
def dist(q,p):
    q=np.array(q); a=np.array(p); b=np.roll(a,-1,0); d=b-a; t=np.clip(((q-a)*d).sum(1)/(d*d).sum(1).clip(1e-9),0,1); return float(np.linalg.norm(a+d*t[:,None]-q,axis=1).min())
def spine(p,step):   # points in the middle of a shape, where the ridge runs
    a=np.array(p); lo,hi=a.min(0),a.max(0); G=np.array([(x,y) for x in np.arange(lo[0]+step/2,hi[0],step) for y in np.arange(lo[1]+step/2,hi[1],step) if inside((x,y),p)]); D=np.array([dist(q,p) for q in G]); k=[]
    for i in np.argsort(-D):
        n=np.linalg.norm(G-G[i],axis=1)<step*1.6
        if D[i]>=D[n].max()-step*.22 and all(np.linalg.norm(G[i]-G[m])>max(step*1.7,D[m]*.75) for m in k): k.append(i)
    return [tuple(G[i]) for i in k]
def smooth(p,closed,n=3,sharp=32):   # rounder long lines; real corners stay corners
    P=[np.array(q,float) for q in p]; N=len(P); out=[]; A=lambda i: P[i%N] if closed else P[min(max(i,0),N-1)]
    def corner(i):
        if not closed and i in(0,N-1): return True
        a,b=A(i)-A(i-1),A(i+1)-A(i); return abs(math.degrees(math.atan2(a[0]*b[1]-a[1]*b[0],a@b)))>sharp
    for i in range(N if closed else N-1):
        p1,p2=A(i),A(i+1); L=np.linalg.norm(p2-p1); out.append(tuple(p1))
        if L<26: continue
        m1=(p2-p1) if corner(i) else (p2-A(i-1))/2*min(1.,2*L/np.linalg.norm(p2-A(i-1))); m2=(p2-p1) if corner((i+1)%N if closed else i+1) else (A(i+2)-p1)/2*min(1.,2*L/np.linalg.norm(A(i+2)-p1))
        for k in range(1,n): t=k/n; out.append(tuple((2*t**3-3*t*t+1)*p1+(t**3-2*t*t+t)*m1+(3*t*t-2*t**3)*p2+(t**3-t*t)*m2))
    return out if closed else out+[tuple(P[-1])]
class Dagger:
    def __init__(s,n): s.n=n; s.V=[]; s.F=[]; s.C=[]; s.t=T[n]; s.k=LONG[n]/1200; s.t={k:([[tuple(q) for q in p] for p in v] if isinstance(v[0][0],list) else [tuple(q) for q in v]) for k,v in s.t.items()}; s.t={k:([smooth(p,True) for p in v] if k in('blade','shell','guard','pommel') else smooth(v,False) if k in('ridge','left','right') else v) for k,v in s.t.items()}
    def relief(s,poly,z,col,extra=(),lines=(),mirror=True,rim=None,shift=0.):
        """triangles inside poly, height z(x,y) on both faces. lines = inner lines kept as edges. rim = thickness of the outline itself"""
        poly=poly if area(poly)>0 else poly[::-1]; P=list(poly); E=[(i,(i+1)%len(poly)) for i in range(len(poly))]
        for L in lines:
            L,closed=L; b=len(P); P+=L; E+=[(b+i,b+i+1) for i in range(len(L)-1)]+([(b+len(L)-1,b)] if closed else [])
        P+=list(extra); v,e,f,ov,*_=geometry.delaunay_2d_cdt([Vector(q) for q in P],E,[],0,1e-4); v=[(q.x,q.y) for q in v]; tri=[t for t in f if inside(tuple(np.mean([v[i] for i in t],0)),poly)]
        on={i for i,q in enumerate(v) if dist(q,poly)<.05}; rf=rim if callable(rim) else (lambda *_:rim or 0.); r=rf(*poly[0]) if rim else 0.
        H=[(rf(*q) if i in on else max(rf(*q),z(*q))) for i,q in enumerate(v)]; cs=[col(*np.mean([v[i] for i in t],0)) if callable(col) else col for t in tri]
        for sd in (1,-1):
            b=len(s.V); s.V+=[(q[0],h*sd+shift,q[1]) for q,h in zip(v,H)]; s.F+=[tuple(b+i for i in (t if sd>0 else t[::-1])) for t in tri]; s.C+=cs
        if r:
            n=len(v); a=len(s.V)-2*n; cnt={}
            for t,c in zip(tri,cs):
                for x,y in zip(t,(*t[1:],t[0])): cnt.setdefault((min(x,y),max(x,y)),[]).append((x,y,c))
            for q in cnt.values():
                if len(q)==1: x,y,c=q[0]; s.F.append((a+y,a+x,a+n+x,a+n+y)); s.C.append(c)
    def grip(s,poly,thin=.62,deep=.85,rings=7,sides=8):
        t=np.array(poly); y=np.linspace(t[:,1].min(),t[:,1].max(),rings+2)[1:-1]; y=np.r_[t[:,1].min()-6,y,t[:,1].max()+4]; R=[]
        for q in y:
            q_=np.clip(q,t[:,1].min()+34,t[:,1].max()-12); X=[a[0]+(b[0]-a[0])*(q_-a[1])/(b[1]-a[1]) for a,b in zip(poly,poly[1:]+poly[:1]) if (a[1]>q_)!=(b[1]>q_)]; R.append((q,(min(X)+max(X))/2,(max(X)-min(X))/2*thin))
        b=len(s.V)
        for q,c,w in R: s.V+=[(c+w*math.cos(a),w*deep*math.sin(a),q) for a in np.arange(sides)*2*math.pi/sides]
        for i in range(len(R)-1):
            for k in range(sides): p,q=b+i*sides+k,b+i*sides+(k+1)%sides; s.F.append((p,p+sides,q+sides,q)); s.C.append('grip')
        s.mid=[(c,q) for q,c,w in R]
    def make(s,y0=905,short=.70):   # a shorter handle than drawn, or its end sits in his knee
        f=lambda y: y if y<y0 else y0+(y-y0)*short
        s.V=[(x,y,f(z)) for x,y,z in s.V]; s.mid=[(c,f(q)) for c,q in s.mid]; g=np.mean(s.mid[1:-1],0); s.at=g; me=bpy.data.meshes.new(s.n); tip=min(v[2] for v in s.V); V=[((x-g[0])*s.k,(y if abs(y)>0 else 0)*s.k,(g[1]-z)*s.k) for x,y,z in s.V]; me.from_pydata(V,[],s.F); me.validate(); 
        for c in COL: m=bpy.data.materials.get(s.n+' '+c) or bpy.data.materials.new(s.n+' '+c); me.materials.append(m)
        me.polygons.foreach_set('material_index',np.array([COL.index(c) for c in s.C],np.int32)); o=bpy.data.objects.new(s.n,me); bpy.context.scene.collection.objects.link(o)
        import bmesh; bm=bmesh.new(); bm.from_mesh(me); bmesh.ops.remove_doubles(bm,verts=bm.verts,dist=1e-5); bmesh.ops.recalc_face_normals(bm,faces=bm.faces); bm.to_mesh(me); bm.free(); print(s.n,len(me.polygons),'faces, point at',round((g[1]-tip)*s.k,3),'end at',round((g[1]-max(v[2] for v in s.V))*s.k,3)); return o
def line_x(L,y):   # x of a long line at height y
    for a,b in zip(L,L[1:]):
        if min(a[1],b[1])<=y<=max(a[1],b[1]) and a[1]!=b[1]: return a[0]+(b[0]-a[0])*(y-a[1])/(b[1]-a[1])
    return L[0][0] if y<L[0][1] else L[-1][0]
def red():
    d=Dagger('red'); t=d.t; bl=t['blade'][0]; rg=t['ridge']; TH=17; lf=smooth(T['red']['blade'][0][:10],False); root=[(300,600),(322,640),(336,690),(334,720),(352,745),(355,772),(374,788),(405,793),(404,803),(292,803)]
    def z(x,y): r=line_x(rg,y); return TH*min(1,(y-9)/120+.25)*(1 if x>=r-.5 else max(0,1-(r-x)/max(8,abs(r-line_x(lf,y)))))
    def col(x,y): return 'light' if x<line_x(rg,y) else ('deep' if inside((x,y),root) else 'body')
    back=[(x-13,y) for x,y in [(396,715),(379,615),(367,500),(359,400),(353,300),(350,200)]]
    d.relief(bl,z,col,lines=[(rg,False),(back,False),(root,True)],rim=2.2)
    sh=t['shell'][0]; core=lambda x,y: 20+min(24,1.05*dist((x,y),sh)); d.relief(sh,core,'shell',extra=spine(sh,15),rim=lambda x,y: 20 if inside((x,y),bl) else 4)
    p=t['pommel'][0]; d.relief(p,lambda x,y: 6+min(26,1.25*dist((x,y),p)),'shell',extra=spine(p,13),rim=4)
    for i,q in enumerate(t['pieces']+t['loose']):
        m=np.mean(q,0); edge=m[0]<line_x(rg,m[1]) and m[1]<600; q=[tuple(m+(np.array(a)-m)*(.55 if edge else .9)) for a in q]; inn=[tuple(m+(np.array(a)-m)*.62) for a in q]; w=[25,24,30,30,14,18,15,21][i]; sf=[0,0,0,0,5,-8,6,0][i]; w=w*(.62 if edge else .85); q=[tuple(a) for a in q]; d.relief(q,lambda x,y,w=w: w,'shell',lines=[(inn,True)],rim=w*.55,shift=sf)
    d.grip(t['grip'][0]); return d
def blue():
    d=Dagger('blue'); t=d.t; bl=t['blade'][0]; L,R=t['left'],t['right']; bo=t['bolt'][0]; TH=17; apex=(374,105)
    ridge=[(412,33),(393,69),apex]
    def z(x,y):
        if inside((x,y),bo) or dist((x,y),bo)<.6: return TH+5
        if y<104: return TH*(y-33)/72*max(0,1-dist((x,y),ridge)/60)
        l,r=line_x(L,y),line_x(R,y); return TH if l-.6<=x<=r+.6 else 3
    def col(x,y):
        if inside((x,y),bo): return 'crack'
        if y<105: r=line_x(ridge,y); return 'light' if x<r else 'body'
        l,r=line_x(L,y),line_x(R,y)
        if l<=x<=r: return 'deep' if y>748 else 'body'
        if x<l: return 'deep' if 372<y<452 or 665<y<745 else 'light'
        return 'deep' if 200<y<318 or 452<y<548 or 662<y<730 else ('light' if y<668 else 'body')
    d.relief(bl,z,col,lines=[(L,False),(R,False),(ridge,False),(bo,True)],extra=[(x,y) for y in (300,420,640) for x in ()],rim=0)
    g=t['guard'][0]; d.relief(g,lambda x,y: 19+min(24,1.05*dist((x,y),g)),'shell',extra=spine(g,14),rim=lambda x,y: 20 if inside((x,y),bl) else 4)
    p=t['pommel'][0]; d.relief(p,lambda x,y: 6+min(26,1.25*dist((x,y),p)),'shell',extra=spine(p,13),rim=4); d.grip(t['grip'][0]); return d
if __name__=='__main__':
    bpy.ops.wm.read_factory_settings(use_empty=True); [f().make() for f in (red,blue)]; bpy.ops.wm.save_as_mainfile(filepath=sys.argv[-1])
