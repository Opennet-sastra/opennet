// OpenNet's surveyed footprints are projected into local east/north/up metres.
// MapLibre owns the shared canvas, context and frame loop.
window.opennetBuildings3d = function (geo, center, theme, onFailure, { buildingTop, plainClasses, patterns, patternCanvas, scenery = { trees: [], goals: [], struct: [] } }) {
  const T = window.THREE;
  if (!geo.features.some(f => f.properties.kind === "building")) return null;
  const origin = maplibregl.MercatorCoordinate.fromLngLat(center);
  const scale = origin.meterInMercatorCoordinateUnits();
  const model = new T.Matrix4().makeScale(scale, -scale, scale);
  model.setPosition(origin.x, origin.y, origin.z);
  const camera = new T.Camera(), scene = new T.Scene();
  // Warm sun in the south-west (as MapLibre's light), so facing walls are lit and the others are not.
  const sun = new T.DirectionalLight("#fff4e0", 1.9);
  sun.position.set(-0.6, -1.15, 1.6);
  scene.add(new T.AmbientLight("#fffaf2", 1.75), sun);
  const batches = new Map();
  let tiles = patterns(theme), selected = null, renderer, map, failed = false;

  // Each material is submitted once. Ranges retain feature IDs so tinting a
  // building touches its colours without allocating another mesh or texture.
  function batch(key) {
    if (!batches.has(key)) batches.set(key, { key, positions: [], uvs: [], normals: [], ranges: [] });
    return batches.get(key);
  }
  function triangle(key, id, tone, points, uvs, normals) {
    const b = batch(key);
    const start = b.positions.length / 3;
    let last = b.ranges[b.ranges.length - 1];
    if (!last || last.id !== id || last.tone !== tone) {
      last = { id, tone, start, count: 0 };
      b.ranges.push(last);
    }
    last.count += 3;
    const face = normals ? null : new T.Vector3().subVectors(points[1], points[0])
      .cross(new T.Vector3().subVectors(points[2], points[0])).normalize();
    points.forEach((p, i) => {
      const n = normals ? normals[i] : face;
      b.positions.push(p.x,p.y,p.z);
      b.normals.push(n.x,n.y,n.z);
      b.uvs.push(...(uvs ? uvs[i] : [p.x / 12, p.y / 12]));
    });
  }
  const at = (p, z) => new T.Vector3(p.x, p.y, z);
  // Whole 3.5 m bays per wall, so no window is cut at a corner.
  function wall(key, id, tone, a, b, bottom, top, rows) {
    const u = Math.max(1, Math.round(a.distanceTo(b) / 3.5)) / 2;
    const p = [at(a,bottom),at(b,bottom),at(b,top),at(a,top)];
    triangle(key,id,tone,[p[0],p[1],p[2]],[[0,0],[u,0],[u,rows]]);
    triangle(key,id,tone,[p[0],p[2],p[3]],[[0,0],[u,rows],[0,rows]]);
  }

  function localRing(coords, hole) {
    const points = coords.slice(0,-1).map(ll => {
      const m = maplibregl.MercatorCoordinate.fromLngLat(ll);
      return new T.Vector2((m.x-origin.x)/scale,(origin.y-m.y)/scale);
    }).filter((p,i,a)=>!i || !p.equals(a[i-1]));
    const area = points.reduce((sum,p,i) => sum+p.cross(points[(i+1)%points.length]),0);
    if ((area < 0) !== hole) points.reverse();
    return points;
  }

  // Use three.js's hole-aware cap triangulation. Keep the actual perimeter
  // separately for windows, parapets and roof heights along courtyard edges.
  function caps(rings) {
    const shape = new T.Shape(rings[0]);
    shape.holes = rings.slice(1).map(r => new T.Path(r));
    const g = new T.ExtrudeGeometry(shape, { depth: 1, bevelEnabled: false });
    const pos = g.attributes.position, result = [];
    for (let i=0; i<g.groups[0].count; i+=3) {
      if (pos.getZ(i)===1 && pos.getZ(i+1)===1 && pos.getZ(i+2)===1) {
        result.push([0,1,2].map(k => new T.Vector2(pos.getX(i+k),pos.getY(i+k))));
      }
    }
    g.dispose();
    return result;
  }
  const midpoint = (a,b) => a.clone().lerp(b,0.5);
  const centreOf = pts => pts.reduce((c,p)=>c.add(p),new T.Vector2()).divideScalar(pts.length);
  function clearance(p,rings) {
    let nearest = Infinity;
    for (const ring of rings) for (let i=0;i<ring.length;i++) {
      const a=ring[i], edge=ring[(i+1)%ring.length].clone().sub(a);
      const t=Math.max(0,Math.min(1,p.clone().sub(a).dot(edge)/(edge.lengthSq()||1)));
      nearest=Math.min(nearest,p.distanceTo(edge.multiplyScalar(t).add(a)));
    }
    return nearest;
  }
  function insideTriangle(p,[a,b,c]) {
    const cross=(u,v)=>v.clone().sub(u).cross(p.clone().sub(u));
    return cross(a,b)>=0 && cross(b,c)>=0 && cross(c,a)>=0;
  }
  function roofAnchor(rings,faces) {
    const average=centreOf(rings[0]);
    const candidates=faces.map(centreOf);
    if (faces.some(f=>insideTriangle(average,f))) candidates.push(average);
    return candidates.reduce((best,p)=>{
      const r=clearance(p,rings);
      return r>best.r ? {p,r} : best;
    },{p:average,r:0});
  }
  function hipRoof(key,id,rings,faces,z) {
    const rise = p => z+Math.min(3,clearance(p,rings)*0.4);
    // A four-cornered wing has two hips and a ridge between the short ends.
    const ring=rings[0];
    if (rings.length===1 && ring.length===4 && ring.every((a,i)=>{
      const b=ring[(i+1)%4], c=ring[(i+2)%4];
      return b.clone().sub(a).cross(c.clone().sub(b))>0;
    })) {
      let [a,b,c,d]=ring;
      if (a.distanceTo(b)>b.distanceTo(c)) [a,b,c,d]=[b,c,d,a];
      const left=midpoint(a,b), right=midpoint(d,c), length=left.distanceTo(right);
      const fraction=Math.min(0.5,(a.distanceTo(b)+c.distanceTo(d))/(4*(length||1)));
      const l=left.clone().lerp(right,fraction), r=right.clone().lerp(left,fraction);
      const vertices=[at(a,z),at(b,z),at(c,z),at(d,z),at(l,rise(l)),at(r,rise(r))];
      for(const f of [[0,1,4],[1,2,5],[1,5,4],[2,3,5],[3,0,4],[3,4,5]])
        triangle(key,id,"white",f.map(i=>vertices[i]));
    } else {
      // Shared midpoint elevations keep adjacent slopes continuous around
      // concave wings and holes. Every exterior eave stays at its survey edge.
      for (const f of faces) {
        const c=centreOf(f), peak=at(c,rise(c));
        for(let i=0;i<3;i++){
          const a=f[i],b=f[(i+1)%3],m=midpoint(a,b),ridge=at(m,rise(m));
          triangle(key,id,"white",[at(a,rise(a)),ridge,peak]);
          triangle(key,id,"white",[ridge,at(b,rise(b)),peak]);
        }
      }
    }
    return rise;
  }
  function parapet(id,a,b,z) {
    const edge=b.clone().sub(a);
    const inward=new T.Vector2(-edge.y,edge.x).normalize().multiplyScalar(0.24);
    const innerA=a.clone().add(inward), innerB=b.clone().add(inward);
    const h=z+0.36;
    wall("solid",id,"sill",a,b,z,h,1);
    wall("solid",id,"sill",innerB,innerA,z,h,1);
    triangle("solid",id,"sill",[at(a,h),at(b,h),at(innerB,h)]);
    triangle("solid",id,"sill",[at(a,h),at(innerB,h),at(innerA,h)]);
  }

  function addPrimitive(g,id,tone) {
    const pos=g.attributes.position,norm=g.attributes.normal,idx=g.index;
    for(let i=0;i<(idx?idx.count:pos.count);i+=3){
      const indices=[0,1,2].map(k=>idx?idx.getX(i+k):i+k);
      triangle("solid",id,tone,indices.map(k=>new T.Vector3().fromBufferAttribute(pos,k)),null,
        indices.map(k=>new T.Vector3().fromBufferAttribute(norm,k)));
    }
    g.dispose();
  }
  const insideRoof = (p,faces) => faces.some(f=>insideTriangle(p,f));
  // Rows of tilted arrays lined up with the longest wall, with walkways between
  // blocks and a margin to the roof edge. `keep` is clear space round a dome.
  function solar(id,rings,faces,z,anchor,keep) {
    let dir=new T.Vector2(1,0),longest=0;
    rings[0].forEach((a,i,r)=>{const e=r[(i+1)%r.length].clone().sub(a);if(e.length()>longest){longest=e.length();dir=e.normalize();}});
    if(dir.x<0) dir.negate(); // arrays tilt towards the south
    const side=new T.Vector2(-dir.y,dir.x),c=anchor.p,W=6,D=2.2,limit=160;
    const point=(u,v)=>c.clone().addScaledVector(dir,u).addScaledVector(side,v);
    const us=rings[0].map(q=>q.clone().sub(c).dot(dir)),vs=rings[0].map(q=>q.clone().sub(c).dot(side));
    for(let i=Math.max(-limit,Math.floor(Math.min(...us)/6.4));i*6.4<Math.max(...us)&&i<limit;i++){
      if(((i%5)+5)%5===4) continue;
      for(let j=Math.max(-limit,Math.floor(Math.min(...vs)/3.6));j*3.6<Math.max(...vs)&&j<limit;j++){
        if(((j%6)+6)%6===5) continue;
        const u=i*6.4,v=j*3.6,q=[point(u,v),point(u+W,v),point(u+W,v+D),point(u,v+D)],m=point(u+W/2,v+D/2);
        if(m.distanceTo(c)<keep||!q.every(k=>insideRoof(k,faces))||clearance(m,rings)<3) continue;
        const [a,b,e,f]=[at(q[0],z+0.35),at(q[1],z+0.35),at(q[2],z+1),at(q[3],z+1)];
        triangle("p-panel",id,"white",[a,b,e],[[0,0],[1,0],[1,1]]);
        triangle("p-panel",id,"white",[a,e,f],[[0,0],[1,1],[0,1]]);
      }
    }
  }
  // A stair head and two water tanks, on the roomiest spot away from the centre.
  function rooftop(id,rings,faces,z,anchor) {
    const spots=faces.flatMap(f=>[centreOf(f),...f.map(v=>v.clone().lerp(anchor.p,0.3))])
      .filter(p=>insideRoof(p,faces)&&clearance(p,rings)>3.2&&p.distanceTo(anchor.p)>9);
    if(!spots.length) return;
    const p=spots.reduce((b,q)=>q.distanceTo(anchor.p)>b.distanceTo(anchor.p)?q:b);
    addPrimitive(new T.BoxGeometry(4,3,2.6).translate(p.x,p.y,z+1.3),id,"wall");
    addPrimitive(new T.BoxGeometry(4.5,3.5,0.25).translate(p.x,p.y,z+2.7),id,"sill");
    const away=p.clone().sub(anchor.p).normalize();
    for(const k of [3.6,5.8]){
      const t=p.clone().addScaledVector(away,-k);
      if(!insideRoof(t,faces)) continue;
      addPrimitive(new T.CylinderGeometry(0.85,0.85,1.7,10).rotateX(Math.PI/2).translate(t.x,t.y,z+0.85),id,"tank");
    }
  }
  function details(p,id,anchor,z) {
    const {p:c,r}=anchor;
    if (r<0.2) return;
    function block(offsetX,offsetY,size,height,tone,base=z) {
      const g=new T.BoxGeometry(size,size,height);
      addPrimitive(g.translate(c.x+offsetX,c.y+offsetY,base+height/2),id,tone);
    }
    if (p.roof_detail==="tower") {
      let base=z;
      for (const [w,h] of [[7,3],[5.5,3],[4,3],[2.4,2.5]]) {
        block(0,0,Math.min(1,r/5)*w,h,"extra.tower",base); base+=h;
      }
    } else if (p.roof_detail==="skylight" || p.roof_detail==="canopy-nw") {
      const offset=p.roof_detail==="canopy-nw"?r*0.25:0;
      block(-offset,offset,Math.min(r*0.8,10),0.8,"extra.sky");
    } else if (p.roof_detail==="lightwell") {
      for(const dx of [-1,1]) for(const dy of [-1,1])
        block(dx*r*0.45,dy*r*0.45,r*0.32,0.09,"extra.well");
    }
    if (Array.isArray(p.dome) && p.dome[0]>0) {
      const [diameter,col]=p.dome;
      const g=new T.SphereGeometry(diameter/2,20,8,0,2*Math.PI,0,Math.PI/2);
      g.rotateX(Math.PI/2).scale(1,1,0.85).translate(c.x,c.y,z);
      addPrimitive(g,id,"extra."+ (["navy","grey"].includes(col)?col:"white"));
    }
  }
  // Facades that differ from the plain bays, by name in the map data.
  const LOOKS={"Knowledge Resource Centre":"p-wall-fins","Vidyut Vihar":"p-wall-band"};
  function tintOf(p) {
    if(["hostel","food","shop","worship"].includes(p.class)) return "tint."+p.class;
    let h=0; for(const ch of String(p.id)) h=(h*31+ch.charCodeAt(0))>>>0;
    return "tint."+(h%3);
  }
  // A thin upright prism from a lon/lat ring (compound walls, posts, flag mast).
  function prism(id,coords,base,top,tone) {
    const ring=localRing(coords,false);
    if(ring.length<3) return;
    for(const face of caps([ring])) triangle("solid",id,tone,face.map(v=>at(v,top)));
    for(let i=0;i<ring.length;i++) wall("solid",id,tone,ring[i],ring[(i+1)%ring.length],base,top,1);
  }
  // Open canopy (`open: true`): only the thin metal-sheet roof; the posts come from `scenery.struct`.
  function openRoof(f) {
    const p=f.properties, top=Number(p.height??4.5), under=top-0.35;
    const roof="p-roof-"+String(p.roof||"WMETAL").toLowerCase();
    const texture=tiles[roof]?roof:"p-roof-wmetal";
    const polys=f.geometry.type==="MultiPolygon"?f.geometry.coordinates:[f.geometry.coordinates];
    for(const poly of polys){
      const rings=poly.map((r,i)=>localRing(r,i>0));
      if(rings[0].length<3) continue;
      const faces=caps(rings);
      for(const face of faces){
        triangle(texture,p.id,"white",face.map(v=>at(v,top)));
        triangle(texture,p.id,"white",face.map(v=>at(v,under)));
      }
      for(const ring of rings) for(let i=0;i<ring.length;i++)
        wall("solid",p.id,"struct.sheetedge",ring[i],ring[(i+1)%ring.length],under,top,1);
    }
  }
  function build(f) {
    if(f.properties.open&&f.geometry.type!=="Point") return openRoof(f);
    const p=f.properties, canopy=p.kind==="roof", plain=plainClasses.includes(p.class);
    const top=canopy ? Number(p.height??6.5) : buildingTop(p);
    const base=canopy ? Number(p.base??6) : 0;
    const roof="p-roof-"+String(p.roof||"CONC").toLowerCase();
    const texture=p.roof==="SOLAR"||!tiles[roof]?"p-roof-conc":roof;
    const sheet=/^sheet/.test(p.wall||"");   // iron-sheet walls: no windows, no cream tint, no parapet
    const face=sheet?"p-wall-"+p.wall:LOOKS[p.name]||"p-wall", tint=sheet?"white":tintOf(p);
    const hip=!plain && !canopy && ["TILE","TILEAGED"].includes(p.roof);
    const wallTop=plain||canopy?top:Math.max(0,Number(p.height??((p.levels??1)*3.5)));
    const floors=Math.max(1,Number(p.levels)||Math.round(wallTop/3.5));
    const tone=canopy?"sill":plain?(p.class==="tier"?"stone":p.class):"white";
    const solid=canopy && p.class!=="rib"?"membrane":"solid";
    const polys=f.geometry.type==="MultiPolygon"?f.geometry.coordinates:[f.geometry.coordinates];
    let largest=null;
    for (const poly of polys) {
      const rings=poly.map((r,i)=>localRing(r,i>0));
      if(rings[0].length<3) continue;
      const faces=caps(rings);
      for(const ring of rings) for(let i=0;i<ring.length;i++) {
        const a=ring[i],b=ring[(i+1)%ring.length];
        // Slivers of wall have no room for a window.
        if(!plain&&!canopy&&a.distanceTo(b)<1.4) wall("solid",p.id,"wall",a,b,base,wallTop,1);
        else wall(plain||canopy?solid:face,p.id,plain||canopy?tone:tint,a,b,base,wallTop,floors/2);
        if(!plain&&!canopy){
          wall("solid",p.id,sheet?"struct.sheetedge":"wallLine",a,b,wallTop,top,1);
          if(!hip&&!sheet) parapet(p.id,a,b,top);
        }
      }
      let elevation=()=>top;
      if(hip) elevation=hipRoof(texture,p.id,rings,faces,top);
      else for(const f of faces) triangle(plain||canopy?solid:texture,p.id,tone,f.map(v=>at(v,top)));
      if(!plain&&!canopy&&!hip&&faces.length&&(p.roof==="SOLAR"||(floors>=2&&(!p.roof||["CONC","WHITE","TAN"].includes(p.roof))))) {
        const anchor=roofAnchor(rings,faces), dome=Array.isArray(p.dome)?p.dome[0]/2+3:0;
        if(p.roof==="SOLAR") solar(p.id,rings,faces,top,anchor,dome);
        else if(anchor.r>5&&p.class!=="worship") rooftop(p.id,rings,faces,top,anchor);
      }
      if((p.roof_detail||p.dome)&&faces.length){
        const area=faces.reduce((sum,[a,b,c])=>sum+Math.abs(b.clone().sub(a).cross(c.clone().sub(a))),0);
        if(!largest||area>largest.area) largest={rings,faces,area,elevation};
      }
    }
    if(largest) {
      const anchor=roofAnchor(largest.rings,largest.faces);
      details(p,p.id,anchor,largest.elevation(anchor.p));
    }
  }

  function recolor(b, oldId, all) {
    const colors=b.geometry.attributes.color, color=new T.Color();
    for(const r of b.ranges){
      if(!all && r.id!==oldId && r.id!==selected) continue;
      const [group,name]=r.tone.split(".");
      const shade=group==="extra"?theme.a.extra[name]:group==="struct"?theme.a.struct[name]:group==="tint"?theme.a.tint[name]??theme.a.tint.any[name]:theme.a[r.tone];
      color.set(shade||"white");
      if(selected!=null && r.id===selected) color.lerp(new T.Color(theme.primary),0.75);
      for(let i=r.start;i<r.start+r.count;i++) colors.setXYZ(i,color.r,color.g,color.b);
    }
    colors.needsUpdate=true;
  }
  const detail = key => key.startsWith("p-wall")?8:4;

  // Trees: one instanced crown and trunk per kind. Only the TREE_LIMIT nearest
  // the view are drawn (the whole campus fits); MapLibre draws their shadows.
  const TREE_LIMIT=3000;
  const spots=scenery.trees.map(f=>{
    const m=maplibregl.MercatorCoordinate.fromLngLat(f.geometry.coordinates);
    const x=(m.x-origin.x)/scale,y=(origin.y-m.y)/scale;
    return {x,y,s:f.properties.s,v:f.properties.v,turn:Math.abs(x*7+y*13)%6.28};
  });
  let crowns=null,palms=null,trunks=null,treesAt=null;
  function flat(points) {
    const g=new T.BufferGeometry();
    g.setAttribute("position",new T.Float32BufferAttribute(points,3));
    g.computeVertexNormals();
    return g;
  }
  function crownShape() { // an icosahedron, slightly squashed: 20 faces
    const t=1.618,k=1/Math.hypot(1,t);
    const v=[[-1,t,0],[1,t,0],[-1,-t,0],[1,-t,0],[0,-1,t],[0,1,t],[0,-1,-t],[0,1,-t],[t,0,-1],[t,0,1],[-t,0,-1],[-t,0,1]];
    const f=[[0,11,5],[0,5,1],[0,1,7],[0,7,10],[0,10,11],[1,5,9],[5,11,4],[11,10,2],[10,7,6],[7,1,8],[3,9,4],[3,4,2],[3,2,6],[3,6,8],[3,8,9],[4,9,5],[2,4,11],[6,2,10],[8,6,7],[9,8,1]];
    return flat(f.flat().flatMap(i=>[v[i][0]*k,v[i][1]*k,v[i][2]*k*0.85]));
  }
  function palmShape() { // eight drooping fronds
    const p=[];
    for(let i=0;i<8;i++){
      const a=i*Math.PI/4,x=Math.cos(a),y=Math.sin(a),w=0.3;
      p.push(0,0,0, x*0.6-y*w,y*0.6+x*w,0.2, x*0.6+y*w,y*0.6-x*w,0.2, x*0.6+y*w,y*0.6-x*w,0.2, x*0.6-y*w,y*0.6+x*w,0.2, x*1.15,y*1.15,-0.3);
    }
    return flat(p);
  }
  function plantTrees() {
    if(!spots.length) return;
    const make=(g)=>{
      const m=new T.InstancedMesh(g,new T.MeshLambertMaterial({side:T.DoubleSide}),Math.min(TREE_LIMIT,spots.length));
      m.count=0; m.frustumCulled=false; scene.add(m); return m;
    };
    crowns=make(crownShape()); palms=make(palmShape());
    trunks=make(new T.CylinderGeometry(0.6,1,1,4,1,true).rotateX(Math.PI/2).translate(0,0,0.5));
  }
  function placeTrees(force) {
    if(!crowns) return;
    const c=maplibregl.MercatorCoordinate.fromLngLat(map.getCenter());
    const x=(c.x-origin.x)/scale,y=(origin.y-c.y)/scale;
    if(!force&&treesAt&&Math.hypot(x-treesAt.x,y-treesAt.y)<30) return;
    treesAt={x,y};
    let near=spots;
    if(spots.length>TREE_LIMIT){
      const d=p=>(p.x-x)**2+(p.y-y)**2;
      near=spots.slice().sort((a,b)=>d(a)-d(b)).slice(0,TREE_LIMIT);
    }
    const m=new T.Matrix4(),q=new T.Quaternion(),up=new T.Vector3(0,0,1),col=new T.Color();
    let nc=0,np=0;
    near.forEach((p,i)=>{
      const palm=p.v===4,r=p.s*(palm?3.2:3.7),stem=palm?7*p.s:2.4*p.s;
      q.setFromAxisAngle(up,p.turn);
      m.compose(new T.Vector3(p.x,p.y,palm?stem:stem+r*0.6),q,new T.Vector3(r,r,r));
      const mesh=palm?palms:crowns,n=palm?np++:nc++;
      mesh.setMatrixAt(n,m);
      mesh.setColorAt(n,col.set(theme.a.tree[p.v][2]).lerp(new T.Color(theme.a.tree[p.v][3]),(p.turn%1)));
      m.compose(new T.Vector3(p.x,p.y,0),q,new T.Vector3(palm?0.22:0.35,palm?0.22:0.35,stem+0.5));
      trunks.setMatrixAt(i,m);
    });
    crowns.count=nc; palms.count=np; trunks.count=near.length;
    trunks.material.color.set(theme.dark?"#231c17":"#77573c");
    for(const t of [crowns,palms,trunks]){ t.instanceMatrix.needsUpdate=true; if(t.instanceColor) t.instanceColor.needsUpdate=true; }
  }
  // White goal frames (7.3 x 2.4 m) on the marked goal lines.
  function goal([a,b]) {
    const [p,q]=[a,b].map(ll=>{const m=maplibregl.MercatorCoordinate.fromLngLat(ll);return new T.Vector2((m.x-origin.x)/scale,(origin.y-m.y)/scale);});
    const mid=midpoint(p,q),turn=Math.atan2(q.y-p.y,q.x-p.x);
    for(const e of [p,q]) addPrimitive(new T.BoxGeometry(0.2,0.2,2.4).translate(e.x,e.y,1.2),null,"sill");
    addPrimitive(new T.BoxGeometry(p.distanceTo(q)+0.2,0.2,0.2).rotateZ(turn).translate(mid.x,mid.y,2.4),null,"sill");
  }

  function finish(b) {
    const g=b.geometry=new T.BufferGeometry();
    g.setAttribute("position",new T.Float32BufferAttribute(b.positions,3));
    g.setAttribute("normal",new T.Float32BufferAttribute(b.normals,3));
    g.setAttribute("uv",new T.Float32BufferAttribute(b.uvs,2));
    g.setAttribute("color",new T.BufferAttribute(new Float32Array(b.positions.length),3));
    b.positions=b.normals=b.uvs=null;
    const translucent=b.key==="membrane";
    const material=b.material=new T.MeshLambertMaterial({ vertexColors:true, side:T.DoubleSide,
      transparent:translucent, opacity:translucent?0.3:1, depthWrite:!translucent });
    if(tiles[b.key]){
      const tex=new T.CanvasTexture(patternCanvas(tiles[b.key],detail(b.key)));
      tex.anisotropy=4;
      tex.colorSpace=T.SRGBColorSpace; tex.wrapS=tex.wrapT=T.RepeatWrapping;
      material.map=tex;
    }
    recolor(b,null,true);
    scene.add(new T.Mesh(g,material));
  }

  function fail() {
    if (failed) return;
    failed=true;
    queueMicrotask(onFailure);
  }
  return {
    id:"opennet-buildings-3d", type:"custom", minzoom:16, renderingMode:"3d",
    onAdd(owner,gl) {
      map=owner;
      try {
        for(const f of geo.features) if(["building","roof"].includes(f.properties.kind)) build(f);
        for(const g of scenery.goals) goal(g);
        for(const s of scenery.struct||[]) prism(s.properties.id,s.geometry.coordinates[0],s.properties.base,s.properties.top,"struct."+s.properties.ck);
        for(const b of batches.values()) finish(b);
        plantTrees();
        if(!batches.size) throw new Error("Empty campus mesh");
        renderer=new T.WebGLRenderer({canvas:map.getCanvas(),context:gl});
        renderer.autoClear=false;
        renderer.debug.onShaderError=fail;
      } catch { fail(); }
    },
    render(gl,args) {
      if(failed||map.getZoom()<this.minzoom||gl.isContextLost()) return;
      try {
        camera.projectionMatrix.fromArray(args.defaultProjectionData.mainMatrix).multiply(model);
        placeTrees();
        renderer.resetState();
        renderer.setViewport(0,0,gl.drawingBufferWidth,gl.drawingBufferHeight);
        renderer.render(scene,camera);
      } catch { fail(); }
    },
    setTheme(next) {
      theme=next;
      tiles=patterns(theme);
      for(const b of batches.values()){
        if(!b.material) continue;
        if(b.material.map){
          b.material.map.image=patternCanvas(tiles[b.key],detail(b.key));
          b.material.map.needsUpdate=true;
        }
        if(b.key==="membrane") b.material.opacity=theme.dark?0.14:0.3;
        recolor(b,null,true);
      }
      if(map) placeTrees(true);
    },
    highlight(id) {
      if(selected===id) return;
      const old=selected;selected=id;
      for(const b of batches.values()) if(b.geometry) recolor(b,old,false);
      map?.triggerRepaint();
    },
    onRemove() {
      for(const b of batches.values()){
        b.geometry?.dispose(); b.material?.map?.dispose(); b.material?.dispose();
      }
      for(const m of [crowns,palms,trunks]) if(m){ m.geometry.dispose(); m.material.dispose(); m.dispose(); }
      crowns=palms=trunks=null;
      batches.clear(); renderer?.dispose(); scene.clear();
    },
  };
};
