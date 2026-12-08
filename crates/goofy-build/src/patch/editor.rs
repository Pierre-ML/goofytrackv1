//! Patches of the editor chunk (the Riviera button).

use super::{Ctx, Patch};
use anyhow::Result;

/// The editor chunk.
pub fn editor(ctx: &Ctx) -> Result<Vec<Patch>> {
    let _ = ctx;
    Ok(vec![
        Patch::replace(
            r"the editor categories tagged",
            r##"s.className="part-panel hidden",(0,i.gn)(this,pe,"f").prepend(s);"##,
            r##"s.className="part-panel hidden",s.dataset.apexCategory=n.configuration.category,(0,i.gn)(this,pe,"f").prepend(s);"##,
        ),
        Patch::replace(
            r"the editor category buttons tagged",
            r##"e=document.createElement("button");e.addEventListener("click",(()=>{(0,i.gn)(this,Kt,"m",Qn).call(this,n.configuration.category)"##,
            r##"e=document.createElement("button");e.dataset.apexCategory=n.configuration.category;e.addEventListener("click",(()=>{(0,i.gn)(this,Kt,"m",Qn).call(this,n.configuration.category)"##,
        ),
        Patch::insert(
            r"Riviera button in the track settings",
            r"k.appendChild(A);",
            r#"const apexRiviera=document.createElement("button");apexRiviera.className="button environment-button",o.environment==Dt.A.Riviera&&(apexRiviera.classList.add("selected"),apexRiviera.disabled=!0),apexRiviera.innerHTML='<img src="images/riviera.svg"> ',apexRiviera.append(document.createTextNode("Riviera")),apexRiviera.addEventListener("click",(()=>{t.playUIClick(),a(Dt.A.Riviera);for(const e of[x,y,A])e.classList.remove("selected"),e.disabled=!1;apexRiviera.classList.add("selected"),apexRiviera.disabled=!0})),k.appendChild(apexRiviera),k.addEventListener("click",(e=>{const n=e.target.closest&&e.target.closest(".environment-button");n&&n!==apexRiviera&&(apexRiviera.classList.remove("selected"),apexRiviera.disabled=!1)}),!0);"#,
        ).with_context(r#"k.appendChild(A);const M=document.createElement("div");M.className="setting""#),
        Patch::replace(
            r"four environment buttons side by side",
            r"width: calc(100% / 3);",
            r"width: calc(100% / 4);",
        ),
        Patch::replace(
            r"Riviera colours in the editor's part list",
            r#"case Dt.A.Desert:t=at.A.Desert}for(const e of(0,i.gn)(this,Gn,"f"))if(null!=e.id)"#,
            r#"case Dt.A.Desert:t=at.A.Desert;break;case Dt.A.Riviera:t=at.A.Summer}for(const e of(0,i.gn)(this,Gn,"f"))if(null!=e.id)"#,
        ),
        Patch::replace(
            r"Riviera colours in the editor's part thumbnails",
            r#"case Dt.A.Desert:e=at.A.Desert}for(const n of(0,i.gn)(this,Gn,"f"))if(n.category==t"#,
            r#"case Dt.A.Desert:e=at.A.Desert;break;case Dt.A.Riviera:e=at.A.Summer}for(const n of(0,i.gn)(this,Gn,"f"))if(n.category==t"#,
        ),
    ])
}
