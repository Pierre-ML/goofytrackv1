//! Patches of the garage chunk (liveries, Body and Wing tabs, rarities).

use super::consts::*;
use super::{Ctx, Patch};
use anyhow::Result;

/// The garage chunk.
pub fn garage(ctx: &Ctx) -> Result<Vec<Patch>> {
    let _ = ctx;
    Ok(vec![
        // the car framed in the space the panels leave free (apex-livery.js frame(): the view shifted right)
        Patch::replace(
            r"the garage camera centred beside the panel",
            r##"(0,i.gn)(this,_n,"f").update())}get camera(){return(0,i.gn)(this,Qn,"f")}"##,
            r##"(0,i.gn)(this,_n,"f").update(),window.ApexLivery?.frame?.((0,i.gn)(this,Qn,"f")))}get camera(){return(0,i.gn)(this,Qn,"f")}"##,
        ),
        // "SPACING OUT" in the garage: the game kept the music off there
        Patch::replace(
            r"music in the garage",
            r#"(0,i.gn)(this,we,"f").update(t,!1,(0,i.gn)(this,Ge,"f"))"#,
            r#"(0,i.gn)(this,we,"f").update(t,!!window.ApexMusic?.allowed("garage"),(0,i.gn)(this,Ge,"f"))"#,
        ),
        Patch::replace(
            r"garage Save saves the car, without the name and flag window",
            r#"v.addEventListener("click",(()=>{a.playUIClick(),(0,i.gn)(this,jn,"f").classList.add("hidden"),(0,i.gn)(this,Wn,"m",he).call(this,(0,i.gn)(this,ne,"f"),(0,i.gn)(this,ie,"f"),(0,i.gn)(this,se,"f"),(()=>{(0,i.gn)(this,jn,"f").classList.remove("hidden"),(0,i.gn)(this,Wn,"m",pe).call(this)}))}))"#,
            r#"v.addEventListener("click",(()=>{a.playUIClick(),(0,i.gn)(this,Wn,"m",pe).call(this)}))"#,
        ),
        Patch::replace(
            r"Switch Profile becomes Liveries",
            r#"x.append(document.createTextNode(e.get("Switch Profile"))),x.addEventListener("click",(()=>{a.playUIClick(),xn.Xx()||("#,
            cat![
                r"x.append(document.createTextNode(",
                LIVERY,
                r"?",
                LIVERY,
                r#".label():e.get("Switch Profile"))),x.addEventListener("click",(()=>{a.playUIClick(),xn.Xx()||"#,
                LIVERY,
                r"&&",
                LIVERY,
                r".open()||("
            ],
        ),
        Patch::replace(
            r"the car saved is the livery picked",
            r#"(0,i.GG)(this,oe,!1,"f"),(0,i.GG)(this,ae,!0,"f")),(0,i.gn)(this,Dn,"f").tryActivatePersistentStorage()"#,
            cat![
                r#"(0,i.GG)(this,oe,!1,"f"),(0,i.GG)(this,ae,!0,"f"),"#,
                LIVERY,
                r"&&",
                LIVERY,
                r#".saved((0,i.gn)(this,ee,"f").token,(0,i.gn)(this,ee,"f").carStyle.serialize())),(0,i.gn)(this,Dn,"f").tryActivatePersistentStorage()"#
            ],
        ),
        Patch::replace(
            r"the cars parked beside the player's are the other liveries",
            r#"const n=(0,i.gn)(this,Tn,"f")[t],e=(0,i.gn)(this,Hn,"f").getUserProfile(t);"#,
            cat![
                r#"const n=(0,i.gn)(this,Tn,"f")[t];if("#,
                LIVERY,
                r"){const e=",
                LIVERY,
                r#".parked(t);null!=e?(n.setCarStyle(y.A.deserializeSafe(e)),n.setVisible(!0)):n.setVisible(!1);continue}const e=(0,i.gn)(this,Hn,"f").getUserProfile(t);"#
            ],
        ),
        // in the constructor, y is a button: the car style class comes from the car itself
        // a visit (2.27): another player's car shown, the garage left unchanged (nothing to save, Quit asks nothing)
        Patch::replace(
            r"the garage hands its car to the liveries",
            r#"(0,i.gn)(this,Wn,"m",re).call(this),(0,i.GG)(this,oe,!1,"f")}dispose(){"#,
            cat![
                r#"(0,i.gn)(this,Wn,"m",re).call(this),(0,i.GG)(this,oe,!1,"f"),"#,
                LIVERY,
                r"&&",
                LIVERY,
                r#".garage({get:()=>(0,i.gn)(this,Sn,"f").getCarStyle().serialize(),set:t=>{const n=(0,i.gn)(this,Sn,"f").getCarStyle().constructor.deserializeSafe(t);(0,i.gn)(this,te,"f").setCarStyle(n),(0,i.gn)(this,Sn,"f").setCarStyle(n),(0,i.GG)(this,oe,!0,"f")},show:t=>{const n=(0,i.gn)(this,Sn,"f").getCarStyle().constructor.deserializeSafe(t);(0,i.gn)(this,te,"f").setCarStyle(n),(0,i.gn)(this,Sn,"f").setCarStyle(n),(0,i.GG)(this,oe,!1,"f")},clean:()=>{(0,i.GG)(this,oe,!1,"f")},save:()=>(0,i.gn)(this,Wn,"m",pe).call(this),dirty:()=>(0,i.gn)(this,oe,"f"),parked:()=>(0,i.gn)(this,Wn,"m",re).call(this),click:()=>a.playUIClick()})}dispose(){"#,
                LIVERY,
                r"&&",
                LIVERY,
                r".garage(null);"
            ],
        ),
        // the wing colour: a fifth picker under Paint, beside Primary and Secondary, following the pattern until it is
        // moved (apex-livery.js keeps that state on the panel: apxWing, apxWingHex)
        Patch::replace(
            r"wing colour picker",
            r#"(0,i.gn)(this,Yt,"m",bn).call(this,n.get("Rims"),g),"#,
            cat![
                r#"(0,i.gn)(this,Yt,"m",bn).call(this,n.get("Rims"),g),(0,i.gn)(this,Yt,"m",bn).call(this,"#,
                LIVERY,
                r"?",
                LIVERY,
                r#".wingLabel():"Wing",d),"#,
                LIVERY,
                r"&&",
                LIVERY,
                r#".wingPicker(this,d.lastChild,(0,i.gn)(this,cn,"f")[4]),(0,i.gn)(this,Yt,"m",bn).call(this,"#,
                LIVERY,
                r"?",
                LIVERY,
                r#".helmetLabel():"Helmet",g),"#,
                LIVERY,
                r"&&",
                LIVERY,
                r#".helmetPicker(this,g.lastChild,(0,i.gn)(this,cn,"f")[5]),"#
            ],
        ),
        Patch::replace(
            r"the car built by the panel has its wing",
            r#"(0,i.gn)(this,cn,"f")[3].color.getHex());(0,i.gn)(this,rn,"f").call(this,t)}"#,
            cat![
                r#"(0,i.gn)(this,cn,"f")[3].color.getHex());"#,
                LIVERY,
                r"&&",
                LIVERY,
                r#".wingStyle(this,t,(0,i.gn)(this,cn,"f")[4]),"#,
                LIVERY,
                r"&&",
                LIVERY,
                r#".helmetStyle(this,t,(0,i.gn)(this,cn,"f")[5]),(0,i.gn)(this,rn,"f").call(this,t)}"#
            ],
        ),
        Patch::replace(
            r"the panel shows the wing of the car",
            r#"setCarStyle(t){(0,i.GG)(this,Kt,t.pattern,"f"),"#,
            r#"setCarStyle(t){this.apxWing=t.wing??0,this.apxWingHex=t.wingHex??null,this.apxWingShown=null,this.apxHelmetHex=t.helmetHex??null,this.apxHelmetShown=null,this.apxWingSelect&&this.apxWingSelect(),(0,i.GG)(this,Kt,t.pattern,"f"),"#,
        ),
        Patch::replace(
            r"the wing picker shows the wing colour",
            r#"(0,i.gn)(this,cn,"f")[3].color=t.rimsColor}}"#,
            cat![
                r#"(0,i.gn)(this,cn,"f")[3].color=t.rimsColor,"#,
                LIVERY,
                r"&&",
                LIVERY,
                r#".wingShow(this,t,(0,i.gn)(this,cn,"f")[4]),"#,
                LIVERY,
                r"&&",
                LIVERY,
                r#".helmetShow(this,t,(0,i.gn)(this,cn,"f")[5])}}"#
            ],
        ),
        // the Wing tab, made like the Exhaust one: dark car, light wings
        Patch::replace(
            r"Wing tab",
            r#"const f=[{title:n.get("Paint"),icon:"images/paint.svg",panel:h},"#,
            r#"{const W=document.createElement("div");W.className="panel options-panel hidden",(0,i.gn)(this,Jt,"f").appendChild(W),this.apxWingPanel=W,this.apxWingTiles=new Map;for(let o=0;o<y.A.wings.length;o++){const l=document.createElement("button");l.addEventListener("click",(()=>{t.playUIClick(),this.apxWing=o,this.apxWingSelect(),(0,i.gn)(this,Yt,"m",dn).call(this)})),o==(this.apxWing??0)&&l.classList.add("selected"),W.appendChild(l),window.ApexRarity&&window.ApexRarity.item("wing",l,o);const q=new y.A(y.A.defaultPattern,y.A.defaultRims,y.A.defaultExhaust,2236962,2236962,1250067,6710886);q.wing=o,q.wingHex=15658734;const m=document.createElement("img");m.className="loading",kt.F(q,(0,i.gn)(this,hn,"f"),{position:new s.Pq0(-1e3,900,-1e3),look:new s.Pq0(0,.1,0),zoom:.6}).then((t=>{m.src=t,m.classList.remove("loading")})),l.appendChild(m),this.apxWingTiles.set(o,l)}this.apxWingSelect=()=>{for(const[t,n]of this.apxWingTiles)t==(this.apxWing??0)?n.classList.add("selected"):n.classList.remove("selected")},this.apxWingScroll=()=>{const t=this.apxWingTiles.get(this.apxWing??0);null!=t&&(0,i.gn)(_t,_t,"m",wn).call(_t,W,t)}}const f=[{title:n.get("Paint"),icon:"images/paint.svg",panel:h},"#,
        ),
        Patch::replace(
            r"Wing tab button",
            r#"{title:n.get("Exhaust"),icon:"images/exhaust.svg",panel:(0,i.gn)(this,an,"f")}]"#,
            cat![
                r#"{title:n.get("Exhaust"),icon:"images/exhaust.svg",panel:(0,i.gn)(this,an,"f")},{title:"#,
                LIVERY,
                r"?",
                LIVERY,
                r#".wingLabel():"Wing",icon:"images/wing.svg",panel:this.apxWingPanel}]"#
            ],
        ),
        Patch::replace(
            r"Wing tab hidden with the others",
            r#"(0,i.gn)(this,an,"f").classList.add("hidden"),e.classList.add("selected")"#,
            r#"(0,i.gn)(this,an,"f").classList.add("hidden"),this.apxWingPanel.classList.add("hidden"),e.classList.add("selected")"#,
        ),
        Patch::replace(
            r"Wing tab camera",
            r#"n.panel==(0,i.gn)(this,an,"f")&&((0,i.gn)(this,Yt,"m",vn).call(this),c(new s.Pq0(2.874291197536667,.9837316369014955,-.7283975369068978)))"#,
            r#"n.panel==(0,i.gn)(this,an,"f")?((0,i.gn)(this,Yt,"m",vn).call(this),c(new s.Pq0(2.874291197536667,.9837316369014955,-.7283975369068978))):n.panel==this.apxWingPanel&&(this.apxWingScroll(),c(new s.Pq0(3.6,2.2,1.5)))"#,
        ),
        // the Body tab, made like the Wing one (build_car.js: the car's own body, then the icons'); the panel keeps
        // apxBody, which apex-livery.js puts on the car it builds
        Patch::replace(
            r"Body tab",
            r#"const f=[{title:n.get("Paint"),icon:"images/paint.svg",panel:h},"#,
            r#"{const W=document.createElement("div");W.className="panel options-panel hidden",(0,i.gn)(this,Jt,"f").appendChild(W),this.apxBodyPanel=W,this.apxBodyTiles=new Map;for(let o=0;o<y.A.bodies.length;o++){const l=document.createElement("button");l.addEventListener("click",(()=>{t.playUIClick(),this.apxBody=o,this.apxBodySelect(),(0,i.gn)(this,Yt,"m",dn).call(this)})),o==(this.apxBody??0)&&l.classList.add("selected"),W.appendChild(l),window.ApexRarity&&window.ApexRarity.item("body",l,o);const q=new y.A(y.A.defaultPattern,y.A.defaultRims,y.A.defaultExhaust,15658734,2236962,1250067,6710886);q.body=o;const m=document.createElement("img");m.className="loading",kt.F(q,(0,i.gn)(this,hn,"f")).then((t=>{m.src=t,m.classList.remove("loading")})),l.appendChild(m),this.apxBodyTiles.set(o,l)}this.apxBodySelect=()=>{for(const[t,n]of this.apxBodyTiles)t==(this.apxBody??0)?n.classList.add("selected"):n.classList.remove("selected")},this.apxBodyScroll=()=>{const t=this.apxBodyTiles.get(this.apxBody??0);null!=t&&(0,i.gn)(_t,_t,"m",wn).call(_t,W,t)}}const f=[{title:n.get("Paint"),icon:"images/paint.svg",panel:h},"#,
        ),
        // first of the tabs; Paint is still the one open
        Patch::replace(
            r"Body tab button",
            r#"const f=[{title:n.get("Paint"),icon:"images/paint.svg",panel:h},"#,
            cat![
                r"const f=[{title:",
                LIVERY,
                r"?",
                LIVERY,
                r#".bodyLabel():"Body",icon:"images/body.svg",panel:this.apxBodyPanel},{title:n.get("Paint"),icon:"images/paint.svg",panel:h},"#
            ],
        ),
        // the tabs: Body, Pattern, Paint, Wing, Exhaust, Rims (the car's shape, its livery, then its parts). The game builds the
        // garage on Paint; it then opens on Body (below)
        Patch::replace(
            r"Paint is the tab open",
            r"let p=f[0];",
            r#"{const o=[this.apxBodyPanel,(0,i.gn)(this,nn,"f"),h,this.apxWingPanel,(0,i.gn)(this,an,"f"),(0,i.gn)(this,sn,"f")];f.sort(((e,t)=>o.indexOf(e.panel)-o.indexOf(t.panel)))}let p=f.find((e=>e.panel==h));"#,
        ),
        Patch::replace(
            r"Paint is the tab picked",
            r#"0==u.length&&e.classList.add("selected")"#,
            r#"n.panel==h&&e.classList.add("selected")"#,
        ),
        // the tab picked without its click sound, when the garage opens
        Patch::replace(
            r"a tab can be picked quietly",
            r#"e.addEventListener("click",(()=>{t.playUIClick();for(const t of u)t.classList.remove("selected");"#,
            r#"e.addEventListener("click",(()=>{this.apxQuiet||t.playUIClick();for(const t of u)t.classList.remove("selected");"#,
        ),
        // its panel shown and the camera moved to it, as when the player clicks it
        Patch::replace(
            r"the garage opens on Body",
            r"r.appendChild(e),u.push(e)}}dispose(){",
            r"r.appendChild(e),u.push(e)}this.apxQuiet=!0,u[f.findIndex((e=>e.panel==this.apxBodyPanel))]?.click(),this.apxQuiet=!1}dispose(){",
        ),
        // the Random button leaves out the items not unlocked (apex-rarity.js)
        // the Random button leaves out the items not unlocked (apex-rarity.js)
        Patch::replace(
            "Random: pattern unlocked",
            r#".filter((t=>(0,i.gn)(this,Xn,"f").isPatternUnlocked(t)))"#,
            r#".filter((t=>(0,i.gn)(this,Xn,"f").isPatternUnlocked(t)&&(!window.ApexRarity||window.ApexRarity.owned("pattern",t))))"#,
        ),
        Patch::replace(
            "Random: rims unlocked",
            r#".filter((t=>(0,i.gn)(this,Xn,"f").isRimsUnlocked(t)))"#,
            r#".filter((t=>(0,i.gn)(this,Xn,"f").isRimsUnlocked(t)&&(!window.ApexRarity||window.ApexRarity.owned("rims",t))))"#,
        ),
        Patch::replace(
            "Random: exhaust unlocked",
            r#".filter((t=>(0,i.gn)(this,Xn,"f").isExhaustUnlocked(t)))"#,
            r#".filter((t=>(0,i.gn)(this,Xn,"f").isExhaustUnlocked(t)&&(!window.ApexRarity||window.ApexRarity.owned("exhaust",t))))"#,
        ),
        Patch::replace(
            r"Body tab hidden with the others",
            r#"this.apxWingPanel.classList.add("hidden"),"#,
            r#"this.apxWingPanel.classList.add("hidden"),this.apxBodyPanel.classList.add("hidden"),"#,
        ),
        Patch::replace(
            r"Body tab camera",
            r":n.panel==this.apxWingPanel&&(this.apxWingScroll(),c(new s.Pq0(3.6,2.2,1.5)))",
            r":n.panel==this.apxWingPanel?(this.apxWingScroll(),c(new s.Pq0(3.6,2.2,1.5))):n.panel==this.apxBodyPanel&&(this.apxBodyScroll(),c(new s.Pq0(2.6,1.4,4.4)))",
        ),
        // the colours picked, not the ones an icon's pattern shows (patch_bundle.js, ICONS): they come back with another pattern
        Patch::replace(
            r"the pickers show the colours picked",
            r#"(0,i.gn)(this,cn,"f")[0].color=t.primaryColor,(0,i.gn)(this,cn,"f")[1].color=t.secondaryColor,"#,
            r#"(0,i.gn)(this,cn,"f")[0].color=new s.Q1f(t.primaryHex),(0,i.gn)(this,cn,"f")[1].color=new s.Q1f(t.secondaryHex),"#,
        ),
        Patch::replace(
            r"the panel shows the body of the car",
            r"setCarStyle(t){this.apxWing=t.wing??0,",
            r"setCarStyle(t){this.apxBody=t.body??0,this.apxBodySelect&&this.apxBodySelect(),this.apxWing=t.wing??0,",
        ),
        // each pattern, rims, exhaust and wing shows its name and rarity, the rarest at the bottom (apex-rarity.js)
        Patch::replace(
            r"pattern rarities",
            r#"(0,i.gn)(this,nn,"f").appendChild(a);"#,
            r#"(0,i.gn)(this,nn,"f").appendChild(a),window.ApexRarity&&window.ApexRarity.item("pattern",a,s);"#,
        ),
        Patch::replace(
            r"rims rarities",
            r#"(0,i.gn)(this,sn,"f").appendChild(l);"#,
            r#"(0,i.gn)(this,sn,"f").appendChild(l),window.ApexRarity&&window.ApexRarity.item("rims",l,o);"#,
        ),
        Patch::replace(
            r"exhaust rarities",
            r#"(0,i.gn)(this,an,"f").appendChild(l);"#,
            r#"(0,i.gn)(this,an,"f").appendChild(l),window.ApexRarity&&window.ApexRarity.item("exhaust",l,o);"#,
        ),
    ])
}
