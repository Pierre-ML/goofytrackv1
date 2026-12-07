//! Patches of the graphics (apex-gfx.js) and the scenery (apex-scenery.js).

use super::{Ctx, Patch};
use anyhow::Result;

/// Graphics (apex-gfx.js).
pub fn graphics(ctx: &Ctx) -> Result<Vec<Patch>> {
    let _ = ctx;
    Ok(vec![
        Patch::insert(
            r"renderer created: soft shadows",
            r".add(new r.dth(3891597,11714755,4.7))",
            r#",window.ApexGfx&&window.ApexGfx.init((0,i.gn)(this,S,"f"),this)"#,
        ),
        // apex-show.js borrows the camera for the picture only (race intro, podium), apex-spectate.js too (spectator, free camera)
        Patch::replace(
            r"before each frame: shadow strength",
            r#"(0,i.gn)(this,S,"f").render((0,i.gn)(this,E,"f"),(0,i.gn)(this,M,"f"))}addMaterial(e){"#,
            r#"window.ApexGfx&&window.ApexGfx.frame((0,i.gn)(this,S,"f"),(0,i.gn)(this,E,"f")),window.ApexScenery&&window.ApexScenery.frame(),window.ApexSpectate&&window.ApexSpectate.before((0,i.gn)(this,E,"f"),(0,i.gn)(this,M,"f")),window.ApexShow&&window.ApexShow.before((0,i.gn)(this,E,"f"),(0,i.gn)(this,M,"f")),(0,i.gn)(this,S,"f").render((0,i.gn)(this,E,"f"),(0,i.gn)(this,M,"f")),window.ApexRoom&&window.ApexRoom.drawn((0,i.gn)(this,M,"f"),(0,i.gn)(this,S,"f")),window.ApexShow&&window.ApexShow.after((0,i.gn)(this,M,"f")),window.ApexSpectate&&window.ApexSpectate.after((0,i.gn)(this,M,"f"))}addMaterial(e){"#,
        ),
        // "Screen pixel density" follows the display's devicePixelRatio, which is 3 or more on some phones and 4K laptops:
        // 2.25x the pixels of a ratio of 2 for a sharpness the eye cannot tell. Capped at 2 (ratios up to 2 are untouched).
        Patch::replace(
            r"pixel density is capped at 2",
            r"getSettingBoolean(O.A.ScreenPixelDensity)??1?window.devicePixelRatio:1",
            r"getSettingBoolean(O.A.ScreenPixelDensity)??1?Math.min(window.devicePixelRatio,2):1",
        ),
        Patch::insert(
            r"sky dome material",
            r"s.side=M.hsX,s.depthWrite=!1,",
            r"window.ApexGfx&&window.ApexGfx.sky(s),",
        ),
        // r is also the geometry the physics reads its vertices from: only its normals are rewritten
        Patch::replace(
            r"track parts are shaded smooth across shallow edges",
            r"const r=vu.pP(i,!0).toNonIndexed();r.computeVertexNormals();",
            r"const r=vu.pP(i,!0).toNonIndexed();r.computeVertexNormals(),window.ApexGfx&&window.ApexGfx.smooth(r);",
        ),
        // three.js's mergeVertices keys every vertex with a string: on the circuits' hundreds of thousands of vertices,
        // three times each (one per part colour), most of the loading time went into it. ApexGfx.merge gives the same
        // geometry with integer keys, and hands the original the geometries it does not handle.
        Patch::replace(
            r"track parts merge their vertices quickly",
            r"const o=vu.ec(r),c=new M.eaF(o,a);",
            r"const o=window.ApexGfx?window.ApexGfx.merge(r,vu.ec):vu.ec(r),c=new M.eaF(o,a);",
        ),
        // Each part is built once per part colour (Summer, Winter, Desert) as the game loads. The circuits are huge and
        // only ever placed in one: their other colours are built the first time a track asks for them (ApexGfx.LazyMap:
        // a Map whose get() builds what was deferred). The game only gets a colour's mesh for parts placed in it.
        Patch::replace(
            r"part colours are kept in a map that can build them later",
            r"colors:new Map(e.colors.map((({id:e})=>[e,null]))),physicsShapeVertices:null};",
            r"colors:new(window.ApexGfx&&window.ApexGfx.LazyMap||Map)(e.colors.map((({id:e})=>[e,null]))),physicsShapeVertices:null};",
        ),
        Patch::replace(
            r"a part colour is built by a function of its own",
            r"let l=null;for(const n of e.colors){const i=[];",
            r"let l=null;const apexColour=n=>{const i=[],apexHidden=[];",
        ),
        Patch::replace(
            r"the circuits' other colours are built when a track needs them",
            r"c=new M.eaF(o,a);t.colors.set(n.id,c),l??(l=r)}if(null==l)",
            r"c=new M.eaF(o,a);return[c,r]};for(const n of e.colors){if(null!=l&&t.colors.defer&&window.ApexGfx.deferColour(l)){t.colors.defer(n.id,()=>apexColour(n)[0]);continue}const[c,r]=apexColour(n);t.colors.set(n.id,c),l??(l=r)}if(null==l)",
        ),
        // meshes whose name ends with "Invisible" (the wall closing Forest Speedway's pit lane) are solid but not drawn:
        // left out of the part's mesh, added to what the physics collides with
        Patch::replace(
            r"a part's invisible meshes are not drawn",
            r"for(const t of e)i.push(t)}const r=vu.pP(i,!0)",
            r"for(const t of e)(/Invisible$/.test(r)?apexHidden:i).push(t)}const r=vu.pP(i,!0)",
        ),
        Patch::replace(
            r"a part's invisible meshes are added to what the physics collides with",
            r"c=new M.eaF(o,a);return[c,r]};",
            r"c=new M.eaF(o,a);if(apexHidden.length){const v=[r.attributes.position.array,...apexHidden.map((e=>(e.index?e.toNonIndexed():e).attributes.position.array))],p=new Float32Array(v.reduce(((e,t)=>e+t.length),0));let k=0;for(const e of v)p.set(e,k),k+=e.length;return[c,{attributes:{position:new M.THS(p,3)}}]}return[c,r]};",
        ),
        // A road with its pit lane open (OPEN_PITS) is drawn in place of the road during an endurance race (apex-room.js,
        // openPits): the loaded parts are kept by id, and the meshes that draw a track's parts say which part they draw
        Patch::replace(
            r"the loaded track parts can be found by id",
            r#"(0,R.gn)(this,fu,"f").set(e.id,t);const r=await i;"#,
            r#"(0,R.gn)(this,fu,"f").set(e.id,t),(self.apexTrackParts=self.apexTrackParts||new Map).set(e.id,t);const r=await i;"#,
        ),
        Patch::replace(
            r"the meshes drawing a track's parts say which part they draw",
            r"const l=new y.ZLX(n.geometry,n.material,o.length);",
            r"const l=new y.ZLX(n.geometry,n.material,o.length);l.userData.apexPart=e.configuration.id,l.userData.apexColor=t;{const m=self.apexPartMeshes=self.apexPartMeshes||new Set;for(const e of m)null==e.parent&&m.delete(e);m.add(l)}",
        ),
    ])
}

/// Scenery (apex-scenery.js).
pub fn scenery(ctx: &Ctx) -> Result<Vec<Patch>> {
    Ok(vec![
        Patch::replace(
            r"mountains are redrawn in detail",
            r#"(0,s.gn)(this,f,"f").scene.add(r),(0,s.GG)(this,A,r,"f")}static createMountainVertices"#,
            r#"(0,s.gn)(this,f,"f").scene.add(r),(0,s.GG)(this,A,r,"f"),window.ApexScenery&&window.ApexScenery.mountains(r)}static createMountainVertices"#,
        ),
        // the physics must keep colliding with the game's own mountains, vertex for vertex
        Patch::replace(
            r"the physics reads the original mountain mesh",
            r#"const e=(0,s.gn)(this,A,"f").geometry;if(!(e.attributes.position instanceof o.THS))throw new Error("Vertices must use BufferAttribute");return Array.from(e.attributes.position.array)}getMountainOffset"#,
            r#"const e=(0,s.gn)(this,A,"f").userData.apexPhysics||(0,s.gn)(this,A,"f").geometry;if(!(e.attributes.position instanceof o.THS))throw new Error("Vertices must use BufferAttribute");return Array.from(e.attributes.position.array)}getMountainOffset"#,
        ),
        // A circuit with land of its own, solid (Forest Speedway, goofy-circuits circuit), has no mountains at all: the game's
        // ring of them, hidden under its scenery, would still stand across its road and its land as invisible hills. The
        // track's bounds say so (from its parts); the game, and the check of records, make the mountains from them.
        Patch::replace(
            r"a track whose circuit brings its own land has its bounds say so",
            r"getBounds(){let e=1/0,t=1/0,n=-1/0,i=-1/0;return this.forEachPart(",
            cat![
                r"getBounds(){const apexBounds=this.apexBounds();let apexLand=!1;return this.forEachPart(((e,t,n,i)=>{apexLand=apexLand||",
                ctx.land_roads_json(),
                r".includes(i)})),apexLand&&(apexBounds.apexOwnLand=!0),apexBounds}apexBounds(){let e=1/0,t=1/0,n=-1/0,i=-1/0;return this.forEachPart("
            ],
        ),
        // the track being played keeps its own bounds, from its parts as they are placed (what makes the mountains in the game)
        Patch::replace(
            r"a track being played whose circuit brings its own land has its bounds say so",
            r#"Number.isFinite(e)&&Number.isFinite(t)&&Number.isFinite(n)&&Number.isFinite(i)?(0,A.GG)(this,d,{min:new y.I9Y(e,t),max:new y.I9Y(n,i)},"f"):(0,A.GG)(this,d,{min:new y.I9Y,max:new y.I9Y},"f")"#,
            cat![
                r#"Number.isFinite(e)&&Number.isFinite(t)&&Number.isFinite(n)&&Number.isFinite(i)?(0,A.GG)(this,d,{min:new y.I9Y(e,t),max:new y.I9Y(n,i)},"f"):(0,A.GG)(this,d,{min:new y.I9Y,max:new y.I9Y},"f");for(const r of(0,A.gn)(this,l,"f"))"#,
                ctx.land_roads_json(),
                r#".includes(r.trackPartData?.configuration?.id)&&((0,A.gn)(this,d,"f").apexOwnLand=!0)"#
            ],
        ),
        Patch::replace(
            r"no mountains round a circuit that brings its own land",
            r"static createMountainVertices(e){const t=new h,",
            r"static createMountainVertices(e){if(e.apexOwnLand)return{vertices:[],offset:new o.Pq0};const t=new h,",
        ),
    ])
}
