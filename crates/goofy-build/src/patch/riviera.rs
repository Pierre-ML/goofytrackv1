//! Patches that add Riviera, a fourth environment.

use super::consts::*;
use super::{Ctx, Patch};
use anyhow::Result;

/// Riviera: a fourth environment.
pub fn riviera(ctx: &Ctx) -> Result<Vec<Patch>> {
    let _ = ctx;
    Ok(vec![
        // Track files store the environment as one byte, checked against the game's list: Riviera is added to it
        // (value 3), so it is saved, loaded and shared like Summer, Winter and Desert. Everywhere the game picks
        // something by environment, Riviera gets Summer's (part colours, shadows), except its plain, its thumbnail
        // and its icon. apex-scenery.js draws its coast, sea and villages in place of the mountains.
        Patch::replace(
            r"Riviera is a valid environment",
            r#"e[e.Summer=0]="Summer",e[e.Winter=1]="Winter",e[e.Desert=2]="Desert""#,
            r#"e[e.Summer=0]="Summer",e[e.Winter=1]="Winter",e[e.Desert=2]="Desert",e[e.Riviera=3]="Riviera""#,
        ),
        Patch::replace(
            r"Riviera ground colour",
            r"case x.A.Desert:t=new o.Q1f(11171394)}return t}",
            cat![
                r"case x.A.Desert:t=new o.Q1f(11171394);break;case x.A.Riviera:t=new o.Q1f(",
                RIVIERA_GROUND,
                r")}return t}"
            ],
        ),
        Patch::replace(
            r"Riviera track parts use the summer colours",
            r"case k.A.Desert:t=x.A.Desert}for(let n=0;",
            r"case k.A.Desert:t=x.A.Desert;break;case k.A.Riviera:t=x.A.Summer}for(let n=0;",
        ),
        Patch::replace(
            r"Riviera shadow colour",
            r"case k.A.Desert:c=new y.Q1f(7958351)}",
            r"case k.A.Desert:c=new y.Q1f(7958351);break;case k.A.Riviera:c=new y.Q1f(2511171)}",
        ),
        Patch::replace(
            r"Riviera tracks have their own group in track lists",
            r"case de.A.Desert:n.appendChild(e)}let a,o,l;",
            r"case de.A.Desert:case de.A.Riviera:n.appendChild(e)}let a,o,l;",
        ),
        Patch::replace(
            r"Riviera group title",
            r#"case de.A.Desert:a="desert",o=(0,i.gn)(this,b,"f").get("Desert"),l="images/desert_colored.svg"}"#,
            r#"case de.A.Desert:a="desert",o=(0,i.gn)(this,b,"f").get("Desert"),l="images/desert_colored.svg";break;case de.A.Riviera:a="riviera",o="Riviera",l="images/riviera_colored.svg"}"#,
        ),
        Patch::replace(
            r"Riviera icon on track cards",
            r#"case de.A.Desert:f="images/desert.svg"}"#,
            r#"case de.A.Desert:f="images/desert.svg";break;case de.A.Riviera:f="images/riviera.svg"}"#,
        ),
        Patch::replace(
            r"Riviera thumbnail colour",
            r"case S.A.Desert:f=237,p=226,g=175}",
            r"case S.A.Desert:f=237,p=226,g=175;break;case S.A.Riviera:f=214,p=238,g=255}",
        ),
        Patch::replace(
            r"Riviera icon on the track page",
            r#"case Cl.A.Desert:S="images/desert.svg"}"#,
            r#"case Cl.A.Desert:S="images/desert.svg";break;case Cl.A.Riviera:S="images/riviera.svg"}"#,
        ),
        Patch::replace(
            r"Riviera colours in the part picker",
            r"case Cl.A.Desert:i=yu.A.Desert}const r=n.colors.get(i);",
            r"case Cl.A.Desert:i=yu.A.Desert;break;case Cl.A.Riviera:i=yu.A.Summer}const r=n.colors.get(i);",
        ),
    ])
}
