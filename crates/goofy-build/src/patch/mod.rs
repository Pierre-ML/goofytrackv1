//! The patches to the game's bundle (ported from the former sources/patch_bundle.js): adds the hooks of the mod's scripts to the game's
//! main bundle, its physics worker, its editor and its garage, which are minified. Always patches from the pristine
//! copies in the build cache, so it can be run again safely.
//!
//! Each patch either inserts text next to an anchor, or replaces `find` with `replace`. The anchor / find text
//! must occur exactly once, otherwise the build stops. The patches are applied in the order they are listed, and
//! a patch may rely on the text a previous one wrote: do not reorder them.
//!
//! The patches are split by theme in the modules below; the lists of each file are joined in [`main_bundle`],
//! [`worker`], [`editor`] and [`garage`].

/// The pieces joined into a string, whether they are `&str` or `String`.
macro_rules! cat {
    ($($part:expr),+ $(,)?) => {{
        let mut text = String::new();
        $( text.push_str(::std::convert::AsRef::<str>::as_ref(&$part)); )+
        text
    }};
}

mod car;
mod circuits;
mod consts;
mod ctx;
mod editor;
mod garage;
mod gfx;
mod host;
mod hud;
mod menus;
mod name_tags;
mod riviera;
mod room;
mod server;
mod track_lists;
mod worker;

pub use ctx::Ctx;

use std::fs;
use std::path::Path;

use anyhow::{bail, Context, Result};

use crate::config::{EDITOR_CHUNK, GARAGE_CHUNK, SUPPORTED_VERSION};
use crate::paths;

/// A change to a file's text.
pub struct Patch {
    name: String,
    change: Change,
}

enum Change {
    /// Replace `find`, which occurs once, with `replace`.
    Replace { find: String, replace: String },
    /// Insert text next to `anchor`, which occurs once (`context`, when given, is the text that occurs once and
    /// starts with the anchor).
    Insert {
        anchor: String,
        insert: String,
        before: bool,
        context: Option<String>,
    },
}

impl Patch {
    pub fn replace(name: impl Into<String>, find: impl Into<String>, replace: impl Into<String>) -> Patch {
        Patch {
            name: name.into(),
            change: Change::Replace {
                find: find.into(),
                replace: replace.into(),
            },
        }
    }

    /// Inserts `insert` right after the anchor.
    pub fn insert(name: impl Into<String>, anchor: impl Into<String>, insert: impl Into<String>) -> Patch {
        Patch {
            name: name.into(),
            change: Change::Insert {
                anchor: anchor.into(),
                insert: insert.into(),
                before: false,
                context: None,
            },
        }
    }

    /// Inserts `insert` right before the anchor.
    pub fn insert_before(name: impl Into<String>, anchor: impl Into<String>, insert: impl Into<String>) -> Patch {
        Patch {
            name: name.into(),
            change: Change::Insert {
                anchor: anchor.into(),
                insert: insert.into(),
                before: true,
                context: None,
            },
        }
    }

    /// The text that has to occur exactly once, when the anchor alone is not enough: it starts with the anchor.
    pub fn with_context(mut self, text: impl Into<String>) -> Patch {
        if let Change::Insert { context, .. } = &mut self.change {
            *context = Some(text.into());
        }
        self
    }

    /// Applies the patch to the code.
    pub fn apply(&self, code: &mut String) -> Result<()> {
        let unique = match &self.change {
            Change::Replace { find, .. } => find,
            Change::Insert { anchor, context, .. } => context.as_ref().unwrap_or(anchor),
        };
        let count = code.matches(unique.as_str()).count();
        if count != 1 {
            bail!(
                "Patch \"{}\": expected 1 match, found {count}. Is this a different game version?",
                self.name
            );
        }
        let at = code.find(unique.as_str()).expect("the text occurs once");
        match &self.change {
            Change::Replace { find, replace } => code.replace_range(at..at + find.len(), replace),
            Change::Insert {
                anchor, insert, before, ..
            } => code.insert_str(if *before { at } else { at + anchor.len() }, insert),
        }
        Ok(())
    }
}

/// Applies the patches to a copy of the original file and writes the result to the output.
fn apply_patches(file: &str, patches: &[Patch], original: &Path, out: &Path) -> Result<()> {
    let source = original.join(file);
    let mut code = String::from_utf8_lossy(&fs::read(&source).with_context(|| format!("cannot read {}", source.display()))?).into_owned();
    for patch in patches {
        patch.apply(&mut code)?;
    }
    let target = out.join(file);
    fs::write(&target, code).with_context(|| format!("cannot write {}", target.display()))
}

/// The patches to `main.bundle.js`, in the order they are applied.
pub fn main_bundle(ctx: &Ctx) -> Result<Vec<Patch>> {
    let mut patches = Vec::new();
    for part in [
        room::room_and_race(ctx)?,
        name_tags::name_tags(ctx)?,
        host::host_screen(ctx)?,
        host::mod_messages(ctx)?,
        track_lists::mod_tracks(ctx)?,
        track_lists::track_of_the_week(ctx)?,
        server::leaderboards(ctx)?,
        server::polytrack_server(ctx)?,
        hud::driving_hud(ctx)?,
        gfx::graphics(ctx)?,
        gfx::scenery(ctx)?,
        riviera::riviera(ctx)?,
        circuits::circuits(ctx)?,
        server::matchmaking(ctx)?,
        server::invite_codes(ctx)?,
        menus::settings_while_driving(ctx)?,
        menus::garage_over_game(ctx)?,
        menus::music(ctx)?,
        menus::account(ctx)?,
        menus::footer(ctx)?,
        menus::profile_editor(ctx)?,
        car::patterns(ctx)?,
        car::wings(ctx)?,
        car::engine_sounds(ctx)?,
        car::gearbox(ctx)?,
        car::lettered_tyres(ctx)?,
        menus::credits(ctx)?,
        worker::engine_choice(ctx)?,
    ] {
        patches.extend(part);
    }
    Ok(patches)
}

/// Patches every file of the game the mod changes, from the pristine copies to the output folder.
/// Returns the summary line to print.
pub fn run(ctx: &Ctx) -> Result<String> {
    let original = paths::originals();
    let out = paths::out();
    let main = main_bundle(ctx)?;
    let worker = worker::worker(ctx)?;
    let editor = editor::editor(ctx)?;
    let garage = garage::garage(ctx)?;
    apply_patches("main.bundle.js", &main, &original, &out)?;
    apply_patches("simulation_worker.bundle.js", &worker, &original, &out)?;
    apply_patches(EDITOR_CHUNK, &editor, &original, &out)?;
    apply_patches(GARAGE_CHUNK, &garage, &original, &out)?;
    Ok(format!(
        "Patched main.bundle.js ({} hooks), the physics worker ({}), the editor ({}) and the garage ({}) for PolyTrack {SUPPORTED_VERSION}, build {}, server {}",
        main.len(),
        worker.len(),
        editor.len(),
        garage.len(),
        ctx.build_id,
        ctx.server_url
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files;

    fn patched(file: &str, patches: &[Patch]) -> String {
        let mut code = files::read_text(&paths::game_files().join(file)).unwrap();
        for patch in patches {
            patch.apply(&mut code).unwrap_or_else(|error| panic!("{file}: {error}"));
        }
        code
    }

    #[test]
    fn every_patch_applies_to_the_games_files() {
        let ctx = Ctx::from_sources();
        let main = patched("main.bundle.js", &main_bundle(&ctx).unwrap());
        assert!(main.contains(&format!("https://goofytrack.test/multiplayer/join?mod={}", ctx.build_id)));
        assert!(main.contains("e[e.Riviera=3]=\"Riviera\""));
        let worker = patched("simulation_worker.bundle.js", &worker::worker(&ctx).unwrap());
        assert!(worker.contains("importScripts(\"lib/goofytrack_physics.js\",\"apex-logic.js\",\"apex-collide.js\""));
        let editor = patched(EDITOR_CHUNK, &editor::editor(&ctx).unwrap());
        assert!(editor.contains("width: calc(100% / 4);"));
        let garage = patched(GARAGE_CHUNK, &garage::garage(&ctx).unwrap());
        assert!(garage.contains("window.ApexLivery.open()"));
    }

    #[test]
    fn the_patch_counts_are_those_of_the_node_build() {
        let ctx = Ctx::from_sources();
        // + 1 et + 2 depuis le build Node : le choix du moteur physique Strox (worker::engine_choice, worker::worker)
        assert_eq!(main_bundle(&ctx).unwrap().len(), 186);
        assert_eq!(worker::worker(&ctx).unwrap().len(), 11);
        assert_eq!(editor::editor(&ctx).unwrap().len(), 6);
        assert_eq!(garage::garage(&ctx).unwrap().len(), 31);
    }

    #[test]
    fn a_method_of_the_game_is_found_between_two_markers() {
        let ctx = Ctx::for_tests();
        assert_eq!(ctx.original_method("first", "third").unwrap(), "first;second;");
        let error = ctx.original_method("first", "missing").unwrap_err().to_string();
        assert_eq!(error, "Method \"first\" not found. Is this a different game version?");
    }

    #[test]
    fn a_replacement_changes_the_text_once() {
        let mut code = "a;b;c".to_string();
        Patch::replace("p", "b;", "B;").apply(&mut code).unwrap();
        assert_eq!(code, "a;B;c");
    }

    #[test]
    fn an_insertion_goes_after_or_before_the_anchor() {
        let mut code = "a;b;c".to_string();
        Patch::insert("after", "b;", "X").apply(&mut code).unwrap();
        Patch::insert_before("before", "c", "Y").apply(&mut code).unwrap();
        assert_eq!(code, "a;b;XYc");
    }

    #[test]
    fn the_context_decides_where_the_insertion_goes() {
        let mut code = "k.add(A);x;k.add(A);y".to_string();
        Patch::insert("ctx", "k.add(A);", "Z")
            .with_context("k.add(A);y")
            .apply(&mut code)
            .unwrap();
        assert_eq!(code, "k.add(A);x;k.add(A);Zy");
    }

    #[test]
    fn a_text_that_is_missing_or_repeated_stops_the_build() {
        let mut code = "a;a;b".to_string();
        let repeated = Patch::replace("repeated", "a;", "").apply(&mut code).unwrap_err().to_string();
        assert_eq!(
            repeated,
            "Patch \"repeated\": expected 1 match, found 2. Is this a different game version?"
        );
        let missing = Patch::insert("missing", "zzz", "").apply(&mut code).unwrap_err().to_string();
        assert!(missing.contains("expected 1 match, found 0"));
        assert_eq!(code, "a;a;b");
    }

    #[test]
    fn the_replacement_is_not_read_as_a_pattern() {
        let mut code = "x".to_string();
        Patch::replace("dollar", "x", "$& $1").apply(&mut code).unwrap();
        assert_eq!(code, "$& $1");
    }
}
