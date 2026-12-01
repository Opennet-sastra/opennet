import json, math, sys
import numpy as np
scene = json.load(open('scene.json'))
geo = json.load(open('/home/punith/code/opennet/assets/map/campus.geojson'))
lab = {l['name']: (l['x'], l['z']) for l in scene['labels']}
def centroid(f):
    g = f['geometry']; r = g['coordinates'][0] if g['type'] == 'Polygon' else g['coordinates'][0][0]
    A = cx = cy = 0
    for (x1, y1), (x2, y2) in zip(r, r[1:]):
        a = x1*y2 - x2*y1; A += a; cx += (x1+x2)*a; cy += (y1+y2)*a
    return cx/(3*A), cy/(3*A)
by = {f['properties']['id']: f for f in geo['features']}
pairs = {  # site label -> our verified feature id
 'kc_canteen':'w674921391','jvc':'w674921389','nirman_vihar':'w674921388','library':'w585519707',
 'soc':'w1434566693','tdc':'w1434566694','ltc':'w1426423760','sashe':'w1426434694','vidyut_vihar':'w674921392',
 'vishwakarma_joth':'w619922803','ahalya':'w682042401','ask1':'w683688503','ask2':'w683688502','ask3':'w1434561457',
 'sandipani_sadan':'w683688504','paramanantha_vihar':'w619922801','chanakya':'w682042402','anasuya':'w682042403',
 'arundhathi':'w682042404','gnana_vihar':'w680857391','gurunath':'r13849970','vashista':'w683688505',
 'rajalakshmi_vihar':'w683688506','polytechnic_college':'w683688515','soccer_field':'w619922798','basketball':'w674921390'}
LAT0, LON0 = 10.7285, 79.019
KX = 111320*math.cos(math.radians(LAT0)); KY = 110574
def to_m(lon, lat): return ((lon-LON0)*KX, (lat-LAT0)*KY)
names = [n for n in pairs if n in lab and pairs[n] in by]
S = np.array([lab[n] for n in names]); G = np.array([to_m(*centroid(by[pairs[n]])) for n in names])
def fit(S, G):  # 2D affine: G = S @ A.T + t
    X = np.hstack([S, np.ones((len(S), 1))]); M, *_ = np.linalg.lstsq(X, G, rcond=None); return M
use = np.ones(len(names), bool)
for it in range(3):
    M = fit(S[use], G[use]); R = np.hypot(*(np.hstack([S, np.ones((len(S),1))]) @ M - G).T)
    use = R < max(12, np.median(R)*3)
A = M[:2].T
sx, sy = np.linalg.norm(A[:,0]), np.linalg.norm(A[:,1]); rot = math.degrees(math.atan2(A[1,0], A[0,0]))
print(f"scale x={sx:.3f} z={sy:.3f} m/unit  rotation={rot:.1f}°  det={np.linalg.det(A):+.3f} (negative = z axis flipped)")
for n, r, u in sorted(zip(names, R, use), key=lambda t: -t[1]): print(f"  {n:<20} {r:6.1f} m {'' if u else '  <- excluded'}")
print(f"median error {np.median(R[use]):.1f} m over {use.sum()} anchors")
json.dump({'M': M.tolist(), 'LAT0': LAT0, 'LON0': LON0, 'KX': KX, 'KY': KY}, open('georef.json', 'w'))
