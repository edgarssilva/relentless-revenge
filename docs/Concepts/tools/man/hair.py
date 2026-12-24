"""spiky hair for the man: bent, tapered locks that grow from the scalp area painted on his head, away from the crown, up on top, over the forehead in front"""
import bpy, bmesh, os, numpy as np
from mathutils import Vector
E=lambda k,d: float(os.environ.get(k,d))
def eye():
    m=bpy.data.objects['Eye.L'].data; P=[v.co for v in m.vertices]; c=sum(P,Vector())/len(P); c.y=min(p.y for p in P); return c
def make(rig):
    me=bpy.data.objects['Body'].data; e=eye(); rg=np.random.default_rng(int(E('SEED',12))); crown=Vector((.012,.045,1.66)); V=[]; F=[]; MI=[]; pts=[]
    sc=[(p.center.copy(),p.normal.copy()) for p in me.polygons if me.materials[p.material_index].name=='Hair']; sc=[(p,n) for p,n in sc if not(p.y<e.y+.07 and p.z<e.z+E('BROW',.045))]
    HOOD=E('HOOD',1)
    if HOOD: sc=[(p,n) for p,n in sc if p.y<E('OY',-.150)+(1.668-p.z)*E('OS',.52)+.012 and p.z>1.535]
    for p,n in sorted(sc,key=lambda _: rg.random()):
        if all((p-q).length>E('GAP',.027 if HOOD else .033) for q,_ in pts): pts.append((p,n))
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
    m=bpy.data.meshes.new('Hair'); m.from_pydata([v[:] for v in V],[],F); o=bpy.data.objects.new('Hair',m); bpy.context.scene.collection.objects.link(o)
    for n,c in (('Hair',None),('Hair light',(.032,.033,.042)),('Hair dark',(.007,.007,.010))):
        mt=bpy.data.materials.get(n) or bpy.data.materials['Hair'].copy(); mt.name=n; m.materials.append(mt)
        if c: mt.node_tree.nodes['Principled BSDF'].inputs['Base Color'].default_value=(*c,1); mt.diffuse_color=(*c,1)
    m.polygons.foreach_set('use_smooth',np.ones(len(F),bool)); m.polygons.foreach_set('material_index',np.array(MI,np.int32)); bm=bmesh.new(); bm.from_mesh(m); bmesh.ops.recalc_face_normals(bm,faces=bm.faces); bm.to_mesh(m); bm.free()
    g=o.vertex_groups.new(name='head'); g.add(list(range(len(V))),1,'REPLACE'); a=o.modifiers.new('a','ARMATURE'); a.object=rig; o.parent=rig; print('hair locks',len(pts)); return o
