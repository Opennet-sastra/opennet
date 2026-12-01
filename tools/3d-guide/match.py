import json, math
import numpy as np
exec(open('tps.py').read().split("for lam in")[0])
model = tps_fit(S, G, 5000)
def to_ll(x, y): return (LON0 + x/KX, LAT0 + y/KY)
cands = []
for f in geo['features']:
    p = f['properties']; g = f['geometry']
    if p['kind'] in ('building', 'area') and g['type'] in ('Polygon', 'MultiPolygon'):
        cands.append((p, np.array(to_m(*centroid(f)))))
    elif p['kind'] == 'poi':
        cands.append((p, np.array(to_m(*g['coordinates']))))
rows = []
for name, (x, z) in sorted(lab.items()):
    w = tps_apply(model, np.array([[x, z]]))[0]
    near = sorted(((np.linalg.norm(c - w), p) for p, c in cands if not (name.startswith('gate') and p.get('class') != 'gate')), key=lambda t: t[0])[:3]
    lon, lat = to_ll(*w)
    rows.append({'site': name, 'lon': round(lon, 6), 'lat': round(lat, 6),
                 'near': [(round(d), p['id'], p['name'] or '', p['kind'], p.get('class')) for d, p in near]})
json.dump(rows, open('matches.json', 'w'), indent=0)
for r in rows:
    d, i, n, k, c = r['near'][0]; d2 = r['near'][1][0]
    flag = 'OK ' if d <= 20 and d2 - d >= 10 else ('?  ' if d <= 35 else 'NEW')
    print(f"{flag} {r['site']:<22} -> {d:3d} m {i[:14]:<14} {n[:26]:<26} ({k}/{c})   next {d2} m {r['near'][1][2][:18]}")
