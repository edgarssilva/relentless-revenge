"""game animations (Mesh2Motion / Quaternius skeleton, CC0) onto the sculpted man. m2m.py [names]"""
from sc import *; import struct
CT={5120:np.int8,5121:np.uint8,5122:np.int16,5123:np.uint16,5125:np.uint32,5126:np.float32}; NC=dict(SCALAR=1,VEC3=3,VEC4=4,MAT4=16)
from meshopt import attributes
def gltf(p):
    b=open(p,'rb').read(); n=struct.unpack('<I',b[12:16])[0]; g=json.loads(b[20:20+n]); bn=b[28+n:]; cache={}
    def view(i):
        if i not in cache:
            bv=g['bufferViews'][i]; x=bv.get('extensions',{}).get('EXT_meshopt_compression')
            if x: assert x['mode']=='ATTRIBUTES',x['mode']; o=x.get('byteOffset',0); cache[i]=(attributes(bn[o:o+x['byteLength']],x['count'],x['byteStride'],x.get('filter')),x['byteStride'])
            else: o=bv.get('byteOffset',0); cache[i]=(bn[o:o+bv['byteLength']],bv.get('byteStride'))
        return cache[i]
    def acc(i):
        a=g['accessors'][i]; c=NC[a['type']]; ty=np.dtype(CT[a['componentType']]); B_,st=view(a['bufferView']); w=c*ty.itemsize; st=st or w; o=a.get('byteOffset',0); X_=np.frombuffer(B_,np.uint8); k=o+np.arange(a['count'])[:,None]*st+np.arange(w); y=np.frombuffer(X_[k].tobytes(),ty).reshape(-1,c).astype(float)
        if a.get('normalized'): y=np.maximum(y/np.iinfo(ty).max,-1)
        return y
    return g,acc
def src(p,fps=30,anim=0):
    g,acc=gltf(p); N=g['nodes']; par={c:i for i,x in enumerate(N) for c in x.get('children',[])}; A=g['animations'][anim]; T0=min(acc(s['input']).min() for s in A['samplers']); T1=max(acc(s['input']).max() for s in A['samplers']); n=max(2,int(round((T1-T0)*fps))+1); t=T0+np.arange(n)/fps
    tr=[np.repeat(np.array(x.get('translation',[0,0,0.]))[None],n,0) for x in N]; ro=[np.repeat(np.array(x.get('rotation',[0,0,0,1.]))[None],n,0) for x in N]; sc_=[np.array(x.get('scale',[1,1,1.])) for x in N]
    for c in A['channels']:
        s=A['samplers'][c['sampler']]; x=acc(s['input'])[:,0]; y=acc(s['output']); k=c['target']['node']; m=s.get('interpolation','LINEAR'); path=c['target']['path']
        if m=='CUBICSPLINE': y=y.reshape(len(x),3,-1)[:,1]
        if path=='scale': continue
        i=np.clip(np.searchsorted(x,t+1e-6,side='right')-1,0,len(x)-1); q=np.minimum(i+1,len(x)-1); f=np.where(q>i,(t-x[i])/np.maximum(x[q]-x[i],1e-9),0)[:,None]; f=np.clip(f,0,1); f=f*0 if m=='STEP' and len(x)>2 and np.median(np.diff(x))<.05 else f
        a,b=y[i],y[q].copy()
        if path=='rotation': b[(a*b).sum(1)<0]*=-1; z=a*(1-f)+b*f; ro[k]=z/np.linalg.norm(z,axis=1,keepdims=True)
        else: tr[k]=a*(1-f)+b*f
    R,P,S={}, {}, {}
    def go(i):
        if i in R: return
        r=Ro.from_quat(ro[i]).as_matrix()
        if i in par: p_=par[i]; go(p_); S[i]=S[p_]*sc_[i]; R[i]=R[p_]@r; P[i]=P[p_]+np.einsum('tij,tj->ti',R[p_],tr[i]*S[p_])
        else: S[i]=sc_[i]; R[i]=r; P[i]=tr[i]
    [go(i) for i in range(len(N))]; sk=g['skins'][0]; ib=acc(sk['inverseBindMatrices']).reshape(-1,4,4).transpose(0,2,1); D,Q,B0={}, {}, {}
    for k,m in zip(sk['joints'],ib): M=np.linalg.inv(m); r=M[:3,:3]/np.linalg.norm(M[:3,:3],axis=0); nm=N[k]['name'].lower(); D[nm]=AX@(R[k]@r.T)@AX.T; Q[nm]=P[k]@AX.T; B0[nm]=AX@M[:3,3]
    return D,Q,B0,n
def fr(d,n): d=unit(d); n=unit(n-d*(n@d)); return np.stack([d,n,np.cross(d,n)],1)
def onman(p,fps=30,anim=0):
    D,Q,b,T=src(p,fps,anim); O=np.repeat(np.eye(3)[None,None],T,0).repeat(NB,1); d=lambda x,y:j[B[y]]-j[B[x]]
    O[:,0]=D['pelvis']; O[:,B['spine']]=D['spine_01']; O[:,B['spine2']]=half(D['spine_01'],D['spine_02']); O[:,B['chest']]=D['spine_02']; O[:,B['chest2']]=D['spine_03']; O[:,B['neck']]=D['neck_01']; O[:,B['head']]=D['head']; O[:,B['neck2']]=half(D['neck_01'],D['head'])
    FN=dict(finger1='thumb',finger2='index',finger3='middle',finger4='ring',finger5='pinky')
    for s in 'LR':
        l='_'+s.lower(); O[:,B['shoulder.'+s]]=D['clavicle'+l]; sg=SGN_[s]
        pn=np.cross(j[B['finger2-1.'+s]]-j[B['hand.'+s]],j[B['finger5-1.'+s]]-j[B['hand.'+s]])*sg; pm=np.cross(b['index_01'+l]-b['hand'+l],b['pinky_01'+l]-b['hand'+l])*sg   # palm
        dn,dm=j[B['finger3-1.'+s]]-j[B['hand.'+s]],b['middle_01'+l]-b['hand'+l]; ha=D['hand'+l]@fr(dm,pm)@fr(dn,pn).T; O[:,B['hand.'+s]]=ha
        ua,fa=d('upper.'+s,'fore.'+s),d('fore.'+s,'hand.'+s); us,fs=b['lowerarm'+l]-b['upperarm'+l],b['hand'+l]-b['lowerarm'+l]
        # both elbows bend the same way: line up the upper arm and the plane of the elbow
        h1,h2=np.cross(ua,fa),np.cross(us,fs); ok=np.linalg.norm(h2)/np.linalg.norm(us)/np.linalg.norm(fs)>.05
        A1=fr(us,h2)@fr(ua,h1).T if ok else between(ua,us); A2=fr(fs,h2)@fr(fa,h1).T if ok else between(fa,fs)
        up=D['upperarm'+l]@A1; fo=D['lowerarm'+l]@A2; a=unit(ua); rel=np.swapaxes(O[:,B['shoulder.'+s]],1,2)@up; O[:,B['upper2.'+s]]=up; O[:,B['upper.'+s]]=up@about(a,-.5*twist(rel,a)); a=unit(fa); tw=twist(np.swapaxes(fo,1,2)@ha,a); O[:,B['fore.'+s]]=fo@about(a,.25*tw); O[:,B['fore2.'+s]]=fo@about(a,.75*tw)
        for f,m in FN.items():
            for k in (1,2,3):
                i=B[f'{f}-{k}.{s}']; dn=j[B[f'{f}-{k+1}.{s}']]-j[i] if k<3 else j[i]-j[B[f'{f}-2.{s}']]; dm=b[f'{m}_0{k+1}{l}']-b[f'{m}_0{k}{l}'] if k<3 else b[f'{m}_03{l}']-b[f'{m}_02{l}']; O[:,i]=D[f'{m}_0{k}{l}']@fr(dm,pm)@fr(dn,pn).T
        th=D['thigh'+l]@between(d('thigh.'+s,'shin.'+s),b['calf'+l]-b['thigh'+l]); sh=D['calf'+l]@between(d('shin.'+s,'foot.'+s),b['foot'+l]-b['calf'+l]); a=unit(d('thigh.'+s,'shin.'+s)); rel=np.swapaxes(O[:,0],1,2)@th; O[:,B['thigh2.'+s]]=th; O[:,B['thigh.'+s]]=th@about(a,-.5*twist(rel,a)); O[:,B['knee.'+s]]=half(th,sh); O[:,B['shin.'+s]]=sh
        c=j[B['toe.'+s]]-j[B['foot.'+s]]; e=b['ball'+l]-b['foot'+l]; R=rz(np.arctan2(e[1],e[0])-np.arctan2(c[1],c[0])); O[:,B['foot.'+s]]=D['foot'+l]@R; O[:,B['toe.'+s]]=D['ball'+l]@R
    leg=lambda x,y,z:np.linalg.norm(x-y)+np.linalg.norm(y-z); k=leg(j[B['thigh.L']],j[B['shin.L']],j[B['foot.L']])/leg(b['thigh_l'],b['calf_l'],b['foot_l']); root=Q['pelvis']*k; hb=b['pelvis']*k; root=root+(j[0]-hb)*[0,1,0]+[0,0,0]
    P=place(O,root,j)   # the ankles go where the animator put them, the knees follow
    for s in 'LR':
        l='_'+s.lower(); t=Q['foot'+l]*k; w=(P[:,B['thigh.'+s]]-Q['thigh'+l]*k); t=t+w*[1,1,0]*.0+(j[B['foot.'+s]]-b['foot'+l]*k)*[0,0,1]; O=legik(O,P,j,s,t); P=place(O,root,j)
    z=min(soles(v,j,O,P,s)[...,2].min() for s in 'LR'); return O,root,P,z,k
if __name__=='__main__':
    os.makedirs('mo',exist_ok=True); L=sys.argv[1:] or [os.path.basename(x)[:-4] for x in sorted(glob.glob('../m2m/*.glb'))]
    for n in L:
        O,root,P,z,k=onman(f'../m2m/{n}.glb'); 
        if abs(z)<.12: root=root-[0,0,z]; P=P-[0,0,z]
        np.savez(f'mo/{n}.npz',G=O,P=P,speed=0.); lw=[soles(v,j,O,P,s)[...,2].min(1) for s in 'LR']; print(f'{n:26s}',len(O),'floor %.3f'%z,'scale %.2f'%k,'foot low %.3f'%np.minimum(*lw).max(),'hips',P[:,0,2].min().round(2),P[:,0,2].max().round(2),'travel',np.ptp(P[:,0,:2],0).round(2))
