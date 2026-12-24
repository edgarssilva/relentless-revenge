import numpy as np; j=np.load('j.npy'); np.savez('mo/rest.npz',G=np.repeat(np.eye(3)[None,None],62,1),P=j[None])
