//! Patches of the car: patterns, wings, bodies, rims, exhausts, engine sounds and tyres (build_car.js, build_patterns.js).

use super::consts::*;
use super::{Ctx, Patch};
use anyhow::Result;

/// The mod's car patterns (build_patterns.js).
pub fn patterns(ctx: &Ctx) -> Result<Vec<Patch>> {
    let _ = ctx;
    Ok(vec![Patch::replace(
        "the mod's patterns follow the game's",
        r#"e[15]={url:"images/pattern_outline.svg"},"#,
        cat![
            r#"e[15]={url:"images/pattern_outline.svg"},"#,
            MOD_PATTERNS
                .iter()
                .enumerate()
                .map(|(i, name)| format!("e[{}]={{url:\"images/pattern_{name}.svg\"}},", 16 + i))
                .collect::<String>(),
        ],
    )])
}

/// Wings, bodies, rims and exhausts (build_car.js, apex-livery.js).
pub fn wings(ctx: &Ctx) -> Result<Vec<Patch>> {
    let _ = ctx;
    Ok(vec![
        // The car style gets a wing (its model, Wing0..) and a wing colour, null while the wings take the pattern
        // and the primary colour as before. Saved in 4 more bytes (16-18 the colour, 19 the wing, its high bit set
        // when the colour is the wing's own): a style with the standard wing painted like the body is written as
        // before, 16 bytes, so cars and records saved before stay the same. The game reads the extra bytes when
        // they are there; multiplayer sends all 20 (binaryLength), which every player of this build reads.
        // The body (build_car.js: 0 the car's own, 1.. the icons') follows in byte 20: a car with the car's own body is
        // saved in 16 or 20 bytes as before.
        // The helmet colour (null: the colour the body gives it) follows in bytes 21-23, byte 24 set to 1 when it has one:
        // a car without one is saved in 16, 20 or 21 bytes as before. Multiplayer sends all 25.
        Patch::replace(
            r"car style: wing fields",
            r"this.pattern=e,this.rims=t,this.exhaust=n,",
            r"this.pattern=e,this.rims=t,this.exhaust=n,this.wing=0,this.wingHex=null,this.body=0,this.helmetHex=null,",
        ),
        Patch::replace(
            r"car style: an icon's pattern keeps its colours",
            r#"get primaryColor(){return new h.Q1f((0,c.gn)(this,r,"f"))}get secondaryColor(){return new h.Q1f((0,c.gn)(this,a,"f"))}"#,
            r#"get primaryColor(){return new h.Q1f(i.iconOf(this.pattern)?.[0]??(0,c.gn)(this,r,"f"))}get secondaryColor(){return new h.Q1f(i.iconOf(this.pattern)?.[1]??(0,c.gn)(this,a,"f"))}"#,
        ),
        Patch::replace(
            r"car style: wing colour",
            r#"get rimsColor(){return new h.Q1f((0,c.gn)(this,o,"f"))}"#,
            r#"get rimsColor(){return new h.Q1f((0,c.gn)(this,o,"f"))}get wingColor(){return new h.Q1f(i.iconOf(this.pattern)?.[0]??this.wingHex??(0,c.gn)(this,r,"f"))}"#,
        ),
        Patch::replace(
            r"car style: equals with the wing",
            r"this.rimsHex==e.rimsHex}",
            r"this.rimsHex==e.rimsHex&&this.wing==e.wing&&this.wingHex==e.wingHex&&this.body==e.body&&this.helmetHex==e.helmetHex}",
        ),
        Patch::replace(
            r"car style: clone with the wing",
            r#"clone(){return new i(this.pattern,this.rims,this.exhaust,(0,c.gn)(this,r,"f"),(0,c.gn)(this,a,"f"),(0,c.gn)(this,s,"f"),(0,c.gn)(this,o,"f"))}"#,
            r#"clone(){const e=new i(this.pattern,this.rims,this.exhaust,(0,c.gn)(this,r,"f"),(0,c.gn)(this,a,"f"),(0,c.gn)(this,s,"f"),(0,c.gn)(this,o,"f"));return e.wing=this.wing,e.wingHex=this.wingHex,e.body=this.body,e.helmetHex=this.helmetHex,e}"#,
        ),
        Patch::replace(
            r"car style: saved as before without a wing of its own",
            r"serialize(){return d.l(this.serializeBinary())}",
            r"serialize(){const e=this.serializeBinary();return d.l(null!=this.helmetHex?e:0!=this.body?e.subarray(0,21):0==this.wing&&null==this.wingHex?e.subarray(0,16):e.subarray(0,20))}",
        ),
        Patch::replace(
            r"car style: wing bytes",
            r#"(0,c.gn)(this,o,"f")>>16&255],13),e}"#,
            r#"(0,c.gn)(this,o,"f")>>16&255],13),e.set([255&(this.wingHex??0),(this.wingHex??0)>>8&255,(this.wingHex??0)>>16&255,this.wing|(null==this.wingHex?0:128),this.body],16),e.set([255&(this.helmetHex??0),(this.helmetHex??0)>>8&255,(this.helmetHex??0)>>16&255,null==this.helmetHex?0:1],21),e}"#,
        ),
        Patch::replace(
            r"car style: reads styles saved without a wing",
            r#"if(e.length<i.binaryLength)throw new Error("Data length is too short")"#,
            r#"if(e.length<16)throw new Error("Data length is too short")"#,
        ),
        Patch::replace(
            r"car style: reads the wing",
            r"return new i(t,n,r,a,s,o,l)}static get defaultPattern",
            r"const W=new i(t,n,r,a,s,o,l);return e.length>=20&&(W.wing=i.isValidWing(127&e[19])?127&e[19]:0,W.wingHex=128&e[19]?e[16]|e[17]<<8|e[18]<<16:null),e.length>=21&&(W.body=i.isValidBody(e[20])?e[20]:0),e.length>=25&&1&e[24]&&(W.helmetHex=e[21]|e[22]<<8|e[23]<<16),W}static get defaultPattern",
        ),
        Patch::replace(
            r"car style: valid wings",
            r"static isValidExhaust(e){return Number.isSafeInteger(e)&&e>=0&&e<i.exhausts.length}",
            cat![
                r"static isValidExhaust(e){return Number.isSafeInteger(e)&&e>=0&&e<i.exhausts.length}static isValidWing(e){return Number.isSafeInteger(e)&&e>=0&&e<i.wings.length}static isValidBody(e){return Number.isSafeInteger(e)&&e>=0&&e<i.bodies.length}static iconOf(e){return ",
                icon_colours(),
                r"[e]??null}static isIcon(e){return null!=i.iconOf(e)}"
            ],
        ),
        Patch::replace(
            r"car style: the wing models",
            r"u.binaryLength=16,",
            cat![
                r"u.binaryLength=25,u.wings=Object.freeze(Array.from({length:",
                WING_COUNT,
                r#"},((e,t)=>Object.freeze({model:"Wing"+t})))),u.bodies=Object.freeze(Array.from({length:"#,
                BODY_COUNT,
                r#"},((e,t)=>Object.freeze({model:0==t?"Body":"Body"+t})))),"#
            ],
        ),
        Patch::replace(
            "car style: the mod's rims",
            r#"e[11]={model:"Wheel11"},"#,
            cat![
                r#"e[11]={model:"Wheel11"},"#,
                (0..MOD_RIMS)
                    .map(|i| format!("e[{}]={{model:\"Wheel{}\"}},", 12 + i, 12 + i))
                    .collect::<String>()
            ],
        ),
        Patch::replace(
            "car style: the mod's exhausts",
            r#"e[7]={model:"Exhaust7"},"#,
            cat![
                r#"e[7]={model:"Exhaust7"},"#,
                (0..MOD_EXHAUSTS)
                    .map(|i| format!("e[{}]={{model:\"Exhaust{}\"}},", 8 + i, 8 + i))
                    .collect::<String>()
            ],
        ),
        Patch::replace(
            r"car: loads the wings",
            r#"B.models={chassis:r(i("Body",!0)),suspension:r(i("Suspension",!0)),rims:a,exhausts:s,"#,
            cat![
                r"const W=new Map,WS={};for(const e of ",
                ROAD_WING_LETTERS_JSON,
                r#")WS[e]=new Map;for(let e=0;e<w.A.wings.length;e++){W.set(e,r(i(w.A.wings[e].model,!0)));for(const t in WS)WS[t].set(e,r(i(w.A.wings[e].model+t,!0)))}const Bd=new Map;for(let e=0;e<w.A.bodies.length;e++)Bd.set(e,r(i(w.A.bodies[e].model,!0)));B.models={chassis:r(i("Body",!0)),suspension:r(i("Suspension",!0)),rims:a,exhausts:s,wings:W,roadWings:WS,bodies:Bd,"#
            ],
        ),
        // on the chassis like the exhaust, after it: the wing's brake light is the one the game lights. The body is
        // the chassis' geometry and materials, swapped (the exhaust and the wing stay on it)
        Patch::replace(
            r"car: puts its wing on",
            r#"(0,l.gn)(this,ye,"f").add((0,l.gn)(this,we,"f"));for(const e of(0,l.gn)(this,xe,"f"))(0,l.gn)(this,me,"f").add(e);"#,
            cat![
                r#"(0,l.gn)(this,ye,"f").add((0,l.gn)(this,we,"f")),this.apxWingMix={value:1},this.apxInk=[{value:new c.Pq0},{value:new c.Pq0}],this.apxSetInks=e=>{const t="#,
                icon_inks(),
                r"[e]??",
                INKS,
                r#";this.apxInk[0].value.set(...t[0]),this.apxInk[1].value.set(...t[1])},this.apxSetInks((0,l.gn)(this,Me,"f").pattern),this.apxWingOf=e=>(B.models.roadWings["#,
                wing_set(r"e.body"),
                r#"]??B.models.wings).get(e.wing).clone(),this.apxWing=this.apxWingOf((0,l.gn)(this,Me,"f")),(0,l.gn)(this,D,"m",We).call(this,this.apxWing),(0,l.gn)(this,ye,"f").add(this.apxWing),this.apxSetBody=e=>{const t=B.models.bodies.get(e).clone();(0,l.gn)(this,D,"m",We).call(this,t);const n=(0,l.gn)(this,ye,"f");(0,l.gn)(this,ge,"f").removeMaterial(n.material),n.geometry=t.geometry,n.material=t.material},0!=(0,l.gn)(this,Me,"f").body&&this.apxSetBody((0,l.gn)(this,Me,"f").body);for(const e of(0,l.gn)(this,xe,"f"))(0,l.gn)(this,me,"f").add(e);"#
            ],
        ),
        Patch::replace(
            r"car: changes its wing and paints it",
            r#"(0,l.gn)(this,Ee,"f").value=(new c.Pq0).setFromColor(e.secondaryColor),(0,l.gn)(this,me,"f").traverse((t=>{if(t instanceof c.eaF){let n;n=Array.isArray(t.material)?t.material:[t.material];for(const t of n)"Main"==t.name?t.color.set(e.primaryColor):"#,
            cat![
                r#"(e.wing!=(0,l.gn)(this,Me,"f").wing||"#,
                wing_set(r"e.body"),
                r"!=",
                wing_set(r#"(0,l.gn)(this,Me,"f").body"#),
                r#")&&((0,l.gn)(this,ye,"f").remove(this.apxWing),(0,l.gn)(this,ge,"f").removeMaterial(this.apxWing.material),this.apxWing=this.apxWingOf(e),(0,l.gn)(this,D,"m",We).call(this,this.apxWing),(0,l.gn)(this,ye,"f").add(this.apxWing)),e.body!=(0,l.gn)(this,Me,"f").body&&(this.apxSetBody(e.body),null!=(0,l.gn)(this,O,"f")&&((0,l.gn)(this,O,"f").source.stop(),(0,l.GG)(this,O,null,"f"))),this.apxWingMix.value=null==e.wingHex||e.constructor.isIcon(e.pattern)?1:0,this.apxSetInks(e.pattern),(0,l.gn)(this,Ee,"f").value=(new c.Pq0).setFromColor(e.secondaryColor),(0,l.gn)(this,me,"f").traverse((t=>{if(t instanceof c.eaF){let n;n=Array.isArray(t.material)?t.material:[t.material];for(const t of n)"Main"==t.name?t.color.set(e.primaryColor):"Wing"==t.name?t.color.set(e.wingColor):"Helmet"==t.name.slice(0,6)?(null==t.userData.apxHelmet&&(t.userData.apxHelmet=t.color.getHex()),t.color.set(e.helmetHex??t.userData.apxHelmet)):"#
            ],
        ),
        // the body's paint, with the pattern left out (carWingPattern 0) when the wing has a colour of its own;
        // a function of its own, as three.js shares the programs of materials whose onBeforeCompile reads the same
        Patch::replace(
            r"car: the wing material",
            r#"for(const e of t)if("Main"==e.name){if(!(e instanceof c._4j))throw new Error("Main material must be MeshStandardMaterial");"#,
            cat![
                r#"for(const e of t)if("Wing"==e.name)e.onBeforeCompile=e=>{e.fragmentShader="uniform sampler2D carColorPattern;\nuniform vec3 carColorSecondary;\nuniform float carWingPattern;\n"#,
                INK_UNIFORMS,
                r#""+e.fragmentShader,e.fragmentShader=e.fragmentShader.replace("vec4 diffuseColor = vec4( diffuse, opacity );",""#,
                shade(r" * carWingPattern"),
                r#""),e.uniforms.carColorPattern=(0,l.gn)(this,Te,"f"),e.uniforms.carColorSecondary=(0,l.gn)(this,Ee,"f"),e.uniforms.carWingPattern=this.apxWingMix,e.uniforms.carInkA=this.apxInk[0],e.uniforms.carInkB=this.apxInk[1],e.defines??(e.defines={}),e.defines.USE_UV=!0},e.needsUpdate=!0;else if("Main"==e.name){if(!(e instanceof c._4j))throw new Error("Main material must be MeshStandardMaterial");"#
            ],
        ),
        Patch::replace(
            r"car: the body's paint has the patterns' inks",
            r#""float colorSource = texture(carColorPattern, vUv).g;\nvec4 diffuseColor = vec4( carColorSecondary * colorSource + diffuse * (1.0 - colorSource), opacity );""#,
            cat![r#"""#, shade(r""), r#"""#],
        ),
        Patch::replace(
            r"car: the body's paint reads the inks",
            r#"carColorSecondary;\n"+e.fragmentShader"#,
            cat![r"carColorSecondary;\n", INK_UNIFORMS, r#""+e.fragmentShader"#],
        ),
        Patch::replace(
            r"car: the body's paint is given the inks",
            r#"e.uniforms.carColorSecondary=(0,l.gn)(this,Ee,"f"),e.defines"#,
            r#"e.uniforms.carColorSecondary=(0,l.gn)(this,Ee,"f"),e.uniforms.carInkA=this.apxInk[0],e.uniforms.carInkB=this.apxInk[1],e.defines"#,
        ),
    ])
}

/// The engine's sound by body (ENGINE_SOUNDS).
pub fn engine_sounds(ctx: &Ctx) -> Result<Vec<Patch>> {
    let _ = ctx;
    Ok(vec![
        Patch::replace(
            "the bodies' engine sounds are loaded",
            r#"l.load("engine",["audio/engine.ogg","audio/engine.mp3"]),"#,
            cat![
                r#"l.load("engine",["audio/engine.ogg","audio/engine.mp3"]),"#,
                ENGINE_SOUNDS
                    .iter()
                    .map(|(_, name)| format!("l.load(\"{name}\",[\"audio/{name}.wav\"]),"))
                    .collect::<String>(),
            ],
        ),
        // (the body changing, the sound playing stops: setCarStyle above, and starts again with the new one)
        Patch::replace(
            r"a body has its engine's sound",
            r#"const e=(0,l.gn)(this,G,"f").getBuffer("engine");if(null!=e&&null!=(0,l.gn)(this,G,"f").context){"#,
            cat![
                r#"const e=(0,l.gn)(this,G,"f").getBuffer("#,
                ENGINE_SOUNDS_JSON,
                r#"[(0,l.gn)(this,Me,"f").body]??"engine")??(0,l.gn)(this,G,"f").getBuffer("engine");if(null!=e&&null!=(0,l.gn)(this,G,"f").context){"#
            ],
        ),
    ])
}

/// The engine through the gears (apex-gearbox.js).
pub fn gearbox(ctx: &Ctx) -> Result<Vec<Patch>> {
    let _ = ctx;
    Ok(vec![
        // the pitch and loudness from the gearbox's revs rather than from the wheels' speed; sound only, no physics
        Patch::replace(
            r"the engine's sound goes through the gears",
            r#"let s;s=n?a?t:Math.max(.7,t/2):a?Math.max(.7,1.15*t):Math.max(.7,t/2),(0,l.gn)(this,O,"f").source.playbackRate.setTargetAtTime(s,0,.05),(0,l.gn)(this,O,"f").gain.gain.setTargetAtTime(Math.min(.285,s/14),0,.05)"#,
            r#"const apxG=window.ApexGearbox&&window.ApexGearbox.engine(this,a,r,n,(0,l.gn)(this,te,"f").brakeLightEnabled,(0,l.gn)(this,Me,"f").body);let s;if(apxG)(0,l.gn)(this,O,"f").source.playbackRate.setTargetAtTime(apxG.pitch,0,.015),(0,l.gn)(this,O,"f").gain.gain.setTargetAtTime(apxG.gain,0,apxG.cutting?.008:.03);else s=n?a?t:Math.max(.7,t/2):a?Math.max(.7,1.15*t):Math.max(.7,t/2),(0,l.gn)(this,O,"f").source.playbackRate.setTargetAtTime(s,0,.05),(0,l.gn)(this,O,"f").gain.gain.setTargetAtTime(Math.min(.285,s/14),0,.05)"#,
        ),
        Patch::replace(
            r"the engaged gear by the speedometer",
            r#"(0,R.gn)(this,La,"f").update((0,R.gn)(this,Xa,"f").getSpeedKmh())"#,
            r#"(0,R.gn)(this,La,"f").update((0,R.gn)(this,Xa,"f").getSpeedKmh()),window.ApexGearbox&&window.ApexGearbox.hud((0,R.gn)(this,Xa,"f")),window.ApexLivery&&window.ApexLivery.drivingCar((0,R.gn)(this,Xa,"f")),window.ApexAccount&&window.ApexAccount.driving&&window.ApexAccount.driving((0,R.gn)(this,Xa,"f"))"#,
        ),
        Patch::replace(
            r"car: the tyres' lettering follows the rims",
            r#""Rim"==t.name&&t.color.set(e.rimsColor)"#,
            cat![
                r#""Rim"==t.name?t.color.set(e.rimsColor):"TireText"==t.name&&t.color.set("#,
                lettering(r"e.rimsHex", r"e.rims"),
                r")"
            ],
        ),
    ])
}

/// Lettered tyres (build_car.js, TURNED_RIMS).
pub fn lettered_tyres(ctx: &Ctx) -> Result<Vec<Patch>> {
    let _ = ctx;
    Ok(vec![
        Patch::replace(
            r"car: lettered rims are turned round rather than mirrored",
            r#"(0,l.gn)(this,D,"m",We).call(this,t);return(1==e||3==e)&&(t.scale.x=-1),t}"#,
            cat![
                r#"(0,l.gn)(this,D,"m",We).call(this,t);return(1==e||3==e)&&("#,
                TURNED_RIMS_JSON,
                r#".includes((0,l.gn)(this,Me,"f").rims)?(t.apxTurn=!0,t.quaternion.setFromAxisAngle(new c.Pq0(0,1,0),Math.PI)):t.scale.x=-1),t}"#
            ],
        ),
        Patch::replace(
            r"car: lettered rims, when the rims change",
            r"i.position.copy(n.position),i.quaternion.copy(n.quaternion),i.scale.copy(n.scale),",
            cat![
                r"i.position.copy(n.position),i.quaternion.copy(n.quaternion),i.apxTurn=(1==t||3==t)&&",
                TURNED_RIMS_JSON,
                r".includes(e.rims),!!n.apxTurn!=i.apxTurn&&i.quaternion.multiply((new c.PTz).setFromAxisAngle(new c.Pq0(0,1,0),Math.PI)),i.scale.x=(1==t||3==t)&&!i.apxTurn?-1:1,"
            ],
        ),
        Patch::replace(
            r"car: lettered rims turn with the wheel",
            r#"o.multiply((new c.PTz).setFromAxisAngle(new c.Pq0(1,0,0),(0,l.gn)(this,pe,"f")[i])),"#,
            r#"o.multiply((new c.PTz).setFromAxisAngle(new c.Pq0(1,0,0),(0,l.gn)(this,pe,"f")[i])),(0,l.gn)(this,xe,"f")[i].apxTurn&&o.multiply((new c.PTz).setFromAxisAngle(new c.Pq0(0,1,0),Math.PI)),"#,
        ),
    ])
}
