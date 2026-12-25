"""spiky hair for the man: bent, tapered locks that grow from the scalp area painted on his head, away from the crown, up on top, over the forehead in front"""
import bpy, bmesh, os, numpy as np
from mathutils import Vector
E=lambda k,d: float(os.environ.get(k,d))
def eye():
    m=bpy.data.objects['Eye.L'].data; P=[v.co for v in m.vertices]; c=sum(P,Vector())/len(P); c.y=min(p.y for p in P); return c
# the hood is off: few and big spikes like drawing N1, because a pixel of the game is 3 cm. where they start on his head (side, back, up), where they point, how long, how wide
SPIKES=[((-.018,-.108,1.668),(-.10,-.42,-.90),.168,.040),((-.062,-.088,1.655),(-.40,-.36,-.85),.170,.042),((.030,-.104,1.668),(.52,-.42,-.80),.135,.034),   # bangs, over his forehead
 ((-.075,-.050,1.640),(-.95,-.25,.10),.140,.044),((.078,-.040,1.635),(.95,-.15,.08),.135,.042),((-.045,-.050,1.680),(-.55,-.25,.85),.165,.048),((.045,-.050,1.685),(.42,-.20,.95),.185,.050),
 ((.075,.020,1.660),(.85,.45,.60),.190,.052),((-.070,.030,1.660),(-.82,.50,.62),.200,.052),((.000,.010,1.695),(-.08,.35,1.),.235,.056),   # swept back by the wind, like drawing W2
 ((.045,.070,1.665),(.42,.95,.55),.210,.054),((-.030,.080,1.655),(-.30,1.,.50),.225,.054),
 ((.045,.090,1.590),(.62,.85,.02),.120,.046),((-.050,.090,1.590),(-.62,.85,.02),.120,.046)]
def make(rig,name='Hair'):
    me=bpy.data.objects['Body'].data; e=eye(); rg=np.random.default_rng(int(E('SEED',12))); crown=Vector((.012,.045,1.66)); V=[]; F=[]; MI=[]; pts=[]
    sc=[(p.center.copy(),p.normal.copy()) for p in me.polygons if me.materials[p.material_index].name=='Hair']; sc=[(p,n) for p,n in sc if not(p.y<e.y+.07 and p.z<e.z+E('BROW',.045))]
    HOOD=E('HOOD',1)
    if HOOD: sc=[(p,n) for p,n in sc if p.y<E('OY',-.150)+(1.668-p.z)*E('OS',.52)+.012 and p.z>1.535]
    for p,n in sorted(sc,key=lambda _: rg.random()):
        if all((p-q).length>E('GAP',.027 if HOOD else .033) for q,_ in pts): pts.append((p,n))
    BIG=[] if HOOD else SPIKES
    if BIG: pts=[]
    for p,n in pts:
        fl=p-crown; fl=fl-n*fl.dot(n); fl=fl.normalized() if fl.length>.004 else Vector((0,1,0)); front=max(0,min(1,(-p.y-.02)/.07)); top=max(0,min(1,(p.z-1.57)/.08)); low=max(0,min(1,(1.50-p.z)/.06))
        L=(E('LEN',.085)+.05*top)*(1-.35*low)*(1-E('BANG',.45)*front*(1-top))*rg.uniform(.75,1.25); w=E('WID',.025)*rg.uniform(.85,1.2)
        d=(n*(E('OUT',.5)-.25*low)+fl*(.55+.35*low)+Vector((0,.22*top*(1-front),.45*top*(1-.6*front)))+Vector((0,-.2,0))*front+Vector(rg.normal(0,.16,3).tolist())).normalized(); q=(d*.7+Vector((0,-.05*front,-.62*front if front>.4 else (-.42 if low>.2 else -.18)))).normalized()
        if HOOD:   # short thick spikes that stick out from under the brim
            r_=lambda k: float(rg.normal(0,k)); sx=p.x/.08; hi=max(0,min(1,(p.z-1.58)/.06)); d=Vector((.75*sx+r_(.20),-1+.35*abs(sx),E('HUP',.10)+.45*hi+.22*(hi>.75)+r_(.22)-.30*abs(sx))).normalized(); q=(d+Vector((.15*sx+r_(.12),.0,-.55+.35*hi+r_(.20)))).normalized(); L=E('HL',.115)*(1+.25*hi)*(1-.25*abs(sx))*rg.uniform(.75,1.25); w=E('HWD',.026)*rg.uniform(.9,1.25)
        a=p-n*.012; c1=a+d*L*.5; c2=c1+q*L*.6; sd=d.cross(n); sd=sd.normalized() if sd.length>.05 else d.orthogonal().normalized(); k0=len(V); c=0 if HOOD else 1 if rg.random()<.28 else (2 if rg.random()<.25 else 0)
        for o,ww,dd in((a,w,d),(c1,w*.78,(d+q).normalized())):
            up=sd.cross(dd).normalized()
            for t in range(5): g=6.2832*t/5; V.append(o+sd*float(np.cos(g))*ww*1.25+up*float(np.sin(g))*ww*.7)
        V.append(c2)
        for t in range(5): F.append((k0+t,k0+(t+1)%5,k0+5+(t+1)%5,k0+5+t)); F.append((k0+5+t,k0+5+(t+1)%5,k0+10)); MI+=[c,c]
    for i,(p,d,L,w) in enumerate(BIG):   # five sided, bent back a little, a sharp tip
        p=Vector(p); d=Vector(d).normalized(); a=p-d*.045; w_=E('PH',0)+i*1.3; q=(d+(Vector((.26*np.sin(w_),E('SWEEP',.45),E('LIFT',.05)+.20*np.cos(w_))) if i>2 else Vector((.10*np.sin(w_),.12,-.1)))).normalized(); L*=E('BIGL',1) if i>2 else 1; c1=p+d*L*.45; c2=c1+q*L*.62; sd=d.cross(Vector((0,.3,1))); sd=sd.normalized() if sd.length>.1 else Vector((1,0,0)); k0=len(V)
        for o,ww,dd in((a,w,d),(c1,w*.74,(d+q).normalized())):
            up=sd.cross(dd).normalized()
            for t in range(5): g=6.2832*t/5; V.append(o+sd*float(np.cos(g))*ww*1.1+up*float(np.sin(g))*ww*.85)
        V.append(c2)
        for t in range(5): F.append((k0+t,k0+(t+1)%5,k0+5+(t+1)%5,k0+5+t)); F.append((k0+5+t,k0+5+(t+1)%5,k0+10)); MI+=[0,0]
        if i not in(0,3,12,13):   # one long side of the spike catches the light, so you can tell them apart
            o=(a+c1)/2; lit=max(range(5),key=lambda t:((V[k0+t]+V[k0+(t+1)%5]+V[k0+5+t]+V[k0+5+(t+1)%5])/4-o).normalized().dot(Vector((-.55,.10,.80)))); MI[len(MI)-10+2*lit+1]=3
            if L>.18: MI[len(MI)-10+2*lit]=3
    m=bpy.data.meshes.new(name); m.from_pydata([v[:] for v in V],[],F); o=bpy.data.objects.new(name,m); bpy.context.scene.collection.objects.link(o)
    for n,c in (('Hair',None),('Hair light',(.032,.033,.042)),('Hair dark',(.007,.007,.010)),('Revenge hair',(.10,.05,.26))):
        mt=bpy.data.materials.get(n) or bpy.data.materials['Hair'].copy(); mt.name=n; m.materials.append(mt)
        if c: mt.node_tree.nodes['Principled BSDF'].inputs['Base Color'].default_value=(*c,1); mt.diffuse_color=(*c,1)
    m.polygons.foreach_set('use_smooth',np.ones(len(F),bool)); m.polygons.foreach_set('material_index',np.array(MI,np.int32)); bm=bmesh.new(); bm.from_mesh(m); bmesh.ops.recalc_face_normals(bm,faces=bm.faces); bm.to_mesh(m); bm.free()
    if BIG: c=Vector((0,.0,1.56)); m.normals_split_custom_set_from_vertices([((v.co-c).normalized()*E('ROUND',.85)+v.normal*(1-E('ROUND',.85))).normalized() for v in m.vertices])   # light falls on it mostly as on one round shape, so it does not flicker
    g=o.vertex_groups.new(name='head'); g.add(list(range(len(V))),1,'REPLACE'); a=o.modifiers.new('a','ARMATURE'); a.object=rig; o.parent=rig; print('hair locks',len(pts)+len(BIG)); return o
