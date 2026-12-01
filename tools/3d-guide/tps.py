import json, math
import numpy as np
exec(open('georef.py').read().split("names = [")[0])  # reuse loaders, pairs, to_m
pairs['library'] = 'w1034973113'  # site "library" = Knowledge Resource Centre
names = [n for n in pairs if n in lab and pairs[n] in by]
S = np.array([lab[n] for n in names], float); G = np.array([to_m(*centroid(by[pairs[n]])) for n in names])
def U(r): return np.where(r == 0, 0, r*r*np.log(r + 1e-12))
def tps_fit(S, G, lam=50.0):
    n = len(S); K = U(np.linalg.norm(S[:, None] - S[None], axis=2)) + lam*np.eye(n)
    P = np.hstack([np.ones((n, 1)), S]); A = np.zeros((n+3, n+3)); A[:n, :n] = K; A[:n, n:] = P; A[n:, :n] = P.T
    b = np.vstack([G, np.zeros((3, 2))]); W = np.linalg.solve(A, b); return S, W
def tps_apply(model, X):
    S, W = model; n = len(S); K = U(np.linalg.norm(X[:, None] - S[None], axis=2))
    return K @ W[:n] + np.hstack([np.ones((len(X), 1)), X]) @ W[n:]
for lam in (5, 50, 500, 5000):
    loo = [np.hypot(*(tps_apply(tps_fit(np.delete(S, i, 0), np.delete(G, i, 0), lam), S[i:i+1]) - G[i])[0]) for i in range(len(S))]
    print(f"lambda={lam:<5} leave-one-out median {np.median(loo):5.1f} m  p80 {np.percentile(loo,80):5.1f} m  max {max(loo):5.1f} m")
