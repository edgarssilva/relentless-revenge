"""the free anime run (Mesh2Motion, CC0) onto the man, 60 poses a second, not changed -> mo/k_run.npz. run after at24.py, which still writes the old 24 a second one"""
from m2m import *
O,r,P,z,k=onman('../m2m/run-anime.glb',60); np.savez('mo/k_run.npz',G=O,P=P-[0,0,z],speed=0.,fps=60.)
