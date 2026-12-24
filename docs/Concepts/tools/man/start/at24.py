"""the moves at the speed they were drawn: 24 pictures a second, whole keys, no in-between blends. writes mo/k_<name>.npz"""
from m2m import *
def low(O,P,drop,wide):
    root=P[:,0]-[0,0,drop]; Q=place(O,root,j)
    for s,g in (('L',1),('R',-1)):
        t=P[:,B['foot.'+s]].copy(); t=t+np.array([g*wide,np.sign(P[:,B['foot.'+s],1].mean()-P[:,0,1].mean())*wide,0]); O=legik(O,Q,j,s,t); Q=place(O,root,j)
    return O,Q
for out,n,drop,wide,a,b in (('run','run-anime',0,0,0,18),('dash','sword-dash-rm',0,0,4,None),('combo','dual-wield-combo',.11,.05,0,None),('cross','dual-wield-cross-slash',.10,.05,0,None),('big','sword-regular-combo',0,0,4,66),('burst','power-burst',0,0,0,None)):
    O,root,P,z,k=onman(f'../m2m/{n}.glb',fps=24); full=len(O); O,P=O[a:b],P[a:b]
    if drop or wide: O,P=low(O.copy(),P,drop,wide)
    lo=[soles(v,j,O,P,s)[...,2].min(1) for s in 'LR']; l=np.minimum(*lo); P=P-[0,0,l.min()] if abs(l.min())<.12 else P; d=dict(G=O,P=P,speed=0.,fps=24.)
    if out=='run':
        vs=[]
        for s,z_ in zip('LR',lo): y=P[:,B['toe.'+s],1]; vy=(np.roll(y,-1)-np.roll(y,1))*12; vs+=vy[(z_-l.min()<.02)&(vy>.5)].tolist()
        d['speed']=np.median(vs); print('run speed %.2f'%d['speed'],'wrap step %.3f usual step %.3f'%(np.abs(P[0]-P[-1]).max(),np.abs(np.diff(P,axis=0)).max()))
    np.savez(f'mo/k_{out}.npz',**d); H=[np.linalg.norm(np.diff(P[:,B['hand.'+s]],axis=0),axis=1)*24 for s in 'LR']; print(out,full,len(O),'\n L',' '.join('%d'%round(x) for x in H[0]),'\n R',' '.join('%d'%round(x) for x in H[1]))
