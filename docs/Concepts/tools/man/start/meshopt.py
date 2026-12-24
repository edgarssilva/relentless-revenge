"""reads the packed animation files (EXT_meshopt_compression, attribute mode)"""
import numpy as np
def attributes(d,count,vs,filt=None):
    ver=d[0]&15; assert d[0]>>4==10,hex(d[0]); pos=1; n=len(d); tail=vs+(vs//4 if ver else 0); last=np.frombuffer(d,np.uint8,vs,n-tail).copy(); chan=d[n-tail+vs:n] if ver else None; bs=min((8192//vs)&~15,256); out=np.zeros((count,vs),np.uint8); V0=(0,2,4,8); V1=(0,1,2,4,8)
    def group(pos,bits):
        if bits==0: return np.zeros(16,np.uint8),pos
        if bits==8: return np.frombuffer(d,np.uint8,16,pos).copy(),pos+16
        o=np.zeros(16,np.uint8); var=pos+2*bits; per=8//bits; k=0; full=(1<<bits)-1; rng=range(per)
        for i in range(2*bits):
            b=d[pos+i]
            for q in rng:
                e=(b>>(q if bits==1 else 8-bits*(q+1)))&full
                if e==full: o[k]=d[var]; var+=1
                else: o[k]=e
                k+=1
        return o,var
    def stream(pos,cnt,table):
        g=((cnt+15)&~15)//16; hs=(g+3)//4; h=d[pos:pos+hs]; pos+=hs; o=[]
        for i in range(g): x,pos=group(pos,table[(h[i//4]>>((i%4)*2))&3]); o.append(x)
        return np.concatenate(o)[:cnt],pos
    for st in range(0,count,bs):
        c=min(bs,count-st); B=np.zeros((c,vs),np.uint8)
        if ver: ctrl=d[pos:pos+vs//4]; pos+=vs//4
        for k in range(vs):
            if not ver: B[:,k],pos=stream(pos,c,V0); continue
            m=(ctrl[k//4]>>((k%4)*2))&3
            if m==3: B[:,k]=np.frombuffer(d,np.uint8,c,pos); pos+=c
            elif m==2: pass
            else: B[:,k],pos=stream(pos,c,V1[m:m+4])
        for k in range(0,vs,4):
            m=(chan[k//4]&3) if ver else 0
            if m==0:
                x=B[:,k:k+4]; z=((-(x&1).astype(np.int16))^(x>>1)).astype(np.uint8); out[st:st+c,k:k+4]=(last[k:k+4].astype(np.uint32)+np.cumsum(z.astype(np.uint32),0)).astype(np.uint8)
            elif m==1:
                x=B[:,k:k+4].copy().view('<u2').astype(np.int64); z=(-(x&1))^(x>>1); out[st:st+c,k:k+4]=((last[k:k+4].copy().view('<u2').astype(np.int64)+np.cumsum(z,0))&0xffff).astype('<u2').view(np.uint8).reshape(c,4)
            else:
                x=B[:,k:k+4].copy().view('<u4').ravel().astype(np.uint64); r=chan[k//4]>>4; x=((x>>np.uint64(32-r))|(x<<np.uint64(r)))&np.uint64(0xffffffff) if r else x; p=np.uint64(last[k:k+4].copy().view('<u4')[0]); o=np.bitwise_xor.accumulate(np.r_[p,x])[1:]; out[st:st+c,k:k+4]=o.astype('<u4').view(np.uint8).reshape(c,4)
        last=out[st+c-1].copy()
    if filt=='QUATERNION':
        q=out.copy().view('<i2').reshape(count,4).astype(float); w=q[:,3].astype(int); ss=(1/np.sqrt(2))/(w|3); xyz=q[:,:3]*ss[:,None]; ww=np.sqrt(np.maximum(1-(xyz**2).sum(1),0)); qc=w&3; r=np.zeros((count,4)); i=np.arange(count)
        for a in range(3): r[i,(qc+1+a)&3]=xyz[:,a]
        r[i,qc&3]=ww; return np.round(r*32767).astype('<i2').tobytes()
    if filt=='EXPONENTIAL':
        x=out.copy().view('<i4').reshape(count,-1); e=x>>24; m=(x<<8)>>8; return np.ldexp(m.astype(float),e).astype('<f4').tobytes()
    assert filt in (None,'NONE'),filt; return out.tobytes()
