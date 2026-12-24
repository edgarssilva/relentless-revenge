"""a bit more muscle on the sculpt: each muscle swells along the skin, strongest in its belly, nothing at the joints"""
import numpy as np
J=dict(sh=(.165,.010,1.345),el=(.294,.004,1.091),wr=(.376,-.063,.882),hip=(.088,-.004,.868),kn=(.139,.012,.452),an=(.171,.042,.080))
st=lambda x,a,b: np.clip((x-a)/(b-a),0,1)**2*(3-2*np.clip((x-a)/(b-a),0,1))
def grow(v,N,k=1.):
    p=v*[1,1,1]; p[:,0]=np.abs(p[:,0]); n=N.copy(); n[:,0]*=np.where(v[:,0]<0,-1,1); d=np.zeros(len(v)); g=lambda c,s: np.exp(-(((p-np.array(c))/np.array(s))**2).sum(1))
    def seg(a,b): a,b=np.array(J[a]),np.array(J[b]); u=b-a; t=(p-a)@u/(u@u); r=np.linalg.norm(p-a-np.outer(np.clip(t,0,1),u),axis=1); return t,r
    t,r=seg('sh','el'); arm=(r<.095)*st(p[:,0],.175,.205); bump=lambda t,c,w: np.exp(-((t-c)/w)**2)
    front=st(-n[:,1],-.1,.6); back=st(n[:,1],-.1,.6)
    d+=arm*(.0085*bump(t,.52,.24)*front+.0095*bump(t,.42,.26)*back+.0055*bump(t,.5,.28))      # biceps, triceps, all round
    d+=.0125*g((.200,.004,1.335),(.050,.070,.060))                                              # shoulder cap
    t,r=seg('el','wr'); d+=(r<.07)*(p[:,0]>.27)*.0085*bump(t,.24,.24)                           # forearm near the elbow
    d+=.0120*g((.085,-.120,1.285),(.075,.070,.055))*st(-n[:,1],.0,.6)                           # chest
    d+=.0130*g((.160,.060,1.215),(.045,.075,.095))*(p[:,0]<.215)                                # lats
    d+=.0100*g((.075,.075,1.330),(.070,.060,.090))*st(n[:,1],-.1,.5)+.0100*g((.075,.030,1.420),(.045,.050,.035))   # upper back, traps
    d+=.0055*st(p[:,2],1.40,1.43)*st(-p[:,2],-1.50,-1.47)*(p[:,0]<.09)                          # neck
    t,r=seg('hip','kn'); d+=(p[:,2]<.86)*(p[:,0]>.03)*(r<.14)*.0090*bump(t,.45,.28); t,r=seg('kn','an'); d+=(p[:,2]<.46)*(r<.09)*.0080*bump(t,.26,.2)*back   # thighs, calves
    return v+N*(k*d)[:,None]
