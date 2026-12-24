"""worn out idle: standing low on bent legs, heavy breathing that starts in the chest and travels to shoulders, head, arms and knees. one breath = 2.4 s"""
from sc import *
def ax(a,deg): a=np.asarray(a,float); return about(a/np.linalg.norm(a),np.radians(np.atleast_1d(deg)))
def L(n,f): d=np.load(f'mo/{n}.npz'); return d['G'][f],d['P'][f]
BOB=.034; HEAVE=1.25; FPS=30; T=72; t=np.arange(T)/T
def ease(x): x=x%1; return np.where(x<.40,.5-.5*np.cos(np.pi*x/.40),.5+.5*np.cos(np.pi*(x-.40)/.60))   # quick breath in, longer breath out
br=lambda lag=0.: ease(t-lag)   # 0 empty, 1 full
TW={}
def make(base='power-up',f0=0,lean=0,**k):
    G,P=L(base,f0); O=np.repeat(G[None],T,0); loc={}   # local turns of the base pose
    for i,p in enumerate(PARENT): loc[i]=G[i] if p<0 else G[p].T@G[i]
    X_,Y_,Z_=np.eye(3); root=np.repeat(P[:1],T,0); b,b1,b2,b3=br(),br(.04),br(.08),br(.13)
    fw=lambda deg: ax(X_,deg)   # + = bend forward
    R=[np.repeat(loc[i][None],T,0) for i in range(NB)]; S=lambda n:B[n]
    # the pose: hips hinge, back rounds, head hangs, arms drop in front of the thighs
    base_=dict(pelvis=k.get('hip',4),spine=5,spine2=5,chest=6,chest2=7,neck=-4,neck2=-3,head=k.get('head',-6)); am=dict(pelvis=-1.5,spine=-2.0,spine2=-2.6,chest=-3.4,chest2=-3.2,neck=2.2,neck2=1.6,head=2.2); lag=dict(pelvis=b,spine=b,spine2=b,chest=b,chest2=b1,neck=b1,neck2=b2,head=b3)
    for n in base_: R[S(n)]=R[S(n)]@fw(base_[n]+HEAVE*am[n]*(lag[n]-.4)+.4*am[n])
    root=root+np.stack([.004*np.sin(2*np.pi*t),0*t,-.016+BOB*b1],1)+[0,k.get('back',0),k.get('low',0)]
    O=np.zeros((T,NB,3,3)); 
    def fkk():
        for i,p in enumerate(PARENT): O[:,i]=R[i] if p<0 else O[:,p]@R[i]
    fkk()
    # arms: hang straight down from the shoulder, a bit forward, elbows soft, swing late after the chest
    for s,g in (('L',1),('R',-1)):
        O[:,S('shoulder.'+s)]=O[:,S('chest2')]@ax(Y_,-g*(7*b1-2))@ax(Z_,-g*6)   # shoulders rise with the breath and hang forward
        ua,fa=j[S('fore.'+s)]-j[S('upper.'+s)],j[S('hand.'+s)]-j[S('fore.'+s)]; sw=b2
        du=np.stack([g*(.50+.06*sw),-.02+.06*sw-.0*t,-1+0*t],1); df=np.stack([g*(.20+.04*b3),-.62+.07*b3,-1+0*t],1); h1=np.cross(ua,fa)
        fr2=lambda d,n:(lambda d,n:np.stack([d,n,np.cross(d,n)],2))(*(lambda d:(d,(lambda n:n/np.linalg.norm(n,axis=1,keepdims=True))(n-d*(n*d).sum(1,keepdims=True))))(d/np.linalg.norm(d,axis=1,keepdims=True)))
        hin=np.cross(du,df); A=lambda d,r: fr2(d,hin)@fr2(np.repeat(r[None],T,0),np.repeat(h1[None],T,0)).transpose(0,2,1)
        up,fo=A(du,ua),A(df,fa); O[:,S('upper2.'+s)]=up; rel=np.swapaxes(O[:,S('shoulder.'+s)],1,2)@up; O[:,S('upper.'+s)]=up@about(unit(ua),-.5*twist(rel,unit(ua))); a_=unit(fa); WG,WP=L(*k.get('hands',('walk',0))); wu,wf=WP[S('fore.'+s)]-WP[S('upper.'+s)],WP[S('hand.'+s)]-WP[S('fore.'+s)]; fr1=lambda d,n:(lambda d,n:np.stack([d,n,np.cross(d,n)],1))(unit(d),unit(n-unit(d)*(n@unit(d)))); fw0=fr1(wf,np.cross(wu,wf))@fr1(fa,h1).T; rel_=fw0.T@WG[S('hand.'+s)]   # hands hang like in a relaxed walk
        tw=np.degrees(twist(rel_[None],a_))[0]; TW[s]=round(float(tw)); O[:,S('fore.'+s)]=fo@ax(unit(fa),tw*.3); O[:,S('fore2.'+s)]=fo@ax(unit(fa),tw*.8); h=fo@rel_; O[:,S('hand.'+s)]=h
        for f in range(1,6):
            for m in (1,2,3): q=S(f'finger{f}-{m}.{s}'); O[:,q]=h@WG[S('hand.'+s)].T@WG[q]
    P_=place(O,root,j)
    for s in 'LR': O=legik(O,P_,j,s,np.repeat(P[None,S('foot.'+s)],T,0)); P_=place(O,root,j)
    z=min(soles(v,j,O,P_,s)[...,2].min() for s in 'LR'); return O,P_-[0,0,z],z
if __name__=='__main__':
    V={'idleP':dict(base='idle-sword',f0=0,hip=20,low=-.03,palm=60,grip=92,head=-2),'idleR':dict(base='idle-sword',f0=0,hip=24,low=-.05,grip=78,back=.03,head=2,inn=.9),'idleQ':dict(base='idle-sword',f0=0,hip=24,low=-.05,palm=100,grip=92,back=.03,head=0),'idleA':dict(base='power-up',f0=0,hip=-8,low=.06,back=.02,palm=80,grip=85),'idleB':dict(base='idle-sword',f0=0,hip=14,low=-.02),'idleC':dict(base='fighting-idle',f0=0,hip=20,low=-.07,back=.05)}
    for n,k in V.items(): O,P,z=make(**k); np.savez(f'mo/{n}.npz',G=O,P=P,speed=0.); print(n,TW,'floor %.3f'%z,'hips %.2f'%P[:,0,2].mean())
